#![allow(clippy::module_inception)]

mod audio;
pub mod cli;
mod clipboard;
mod commands;
mod dictionary;
mod engine;
mod formatting_rules;
mod history;
mod http_api;
mod llm;
mod model;
mod onboarding;
mod overlay;
mod settings;
mod shortcuts;
mod smartmic;
mod stats;
mod utils;
mod wake_word;

#[cfg(target_os = "linux")]
pub use utils::platform::is_wayland_session;

use crate::shortcuts::init_shortcuts;
use audio::preload_engine;
use audio::types::AudioState;
use commands::*;
use dictionary::Dictionary;
use http_api::HttpApiState;
use llm::is_transform_processing;
use log::{debug, error, info, warn};
use model::Model;
use overlay::tray::setup_tray;
use smartmic::SmartMicState;
use std::str::FromStr;
use std::sync::Arc;
use tauri::{DeviceEventFilter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_log::{Target, TargetKind, TimezoneStrategy};
use wake_word::types::WakeWordState;

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(main_window) = app.get_webview_window("main") {
        // Wayland compositors flag hidden-to-tray windows as minimised;
        // `show()` alone leaves the webview frozen (Handy pattern).
        match main_window.unminimize() {
            Ok(_) => (),
            Err(e) => warn!("Failed to unminimize window: {}", e),
        }
        match main_window.show() {
            Ok(_) => (),
            Err(e) => error!("Failed to show window: {}", e),
        }
        match main_window.set_focus() {
            Ok(_) => (),
            Err(e) => error!("Failed to focus window: {}", e),
        }
    } else {
        warn!("Main window not found");
    }
}

fn exit_on_setup_error<F>(
    setup: F,
) -> impl FnOnce(&mut tauri::App) -> Result<(), Box<dyn std::error::Error>> + Send + 'static
where
    F: FnOnce(&mut tauri::App) -> Result<(), Box<dyn std::error::Error>> + Send + 'static,
{
    move |app| match setup(app) {
        Ok(()) => Ok(()),
        Err(e) => {
            error!("Fatal: failed to start Murmure: {}", e);
            std::process::exit(1);
        }
    }
}

pub fn run() {
    crate::utils::panic_hook::install();

    // rustls 0.23 panics on first TLS load without an explicit CryptoProvider.
    if rustls::crypto::ring::default_provider()
        .install_default()
        .is_err()
    {
        log::warn!("Rustls crypto provider was already installed");
    }

    let is_transcribe = matches!(
        cli::parse_raw_args(&std::env::args().collect::<Vec<_>>()),
        Ok(Some(cli::CliCommand::Transcribe { .. }))
    );

    // transcribe keeps stdout for the transcription only; logs go to stderr.
    let log_targets = if is_transcribe {
        vec![Target::new(TargetKind::Stderr)]
    } else {
        vec![
            Target::new(TargetKind::Stdout),
            Target::new(TargetKind::Webview),
            Target::new(TargetKind::LogDir { file_name: None }),
        ]
    };

    let mut builder = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets(log_targets)
                .timezone_strategy(TimezoneStrategy::UseLocal)
                .max_file_size(crate::utils::log_watchdog::MAX_LOG_FILE_SIZE as u128)
                .level(log::LevelFilter::Trace)
                .level_for("ort", log::LevelFilter::Warn)
                .level_for("ort::logging", log::LevelFilter::Warn)
                .level_for("zbus", log::LevelFilter::Warn)
                .level_for("tracing", log::LevelFilter::Warn)
                .level_for("symphonia_core", log::LevelFilter::Warn)
                .level_for("symphonia_bundle_mp3", log::LevelFilter::Warn)
                .level_for("enigo", log::LevelFilter::Info)
                .level_for("reqwest", log::LevelFilter::Info)
                .level_for("hyper_util", log::LevelFilter::Info)
                .level_for("tauri_plugin_updater", log::LevelFilter::Info)
                .level_for("arboard", log::LevelFilter::Info)
                .filter(|metadata| metadata.level() <= log::max_level())
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build());

    if !is_transcribe {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            match cli::parse_raw_args(&args) {
                Ok(Some(cli::CliCommand::Import {
                    file_path,
                    strategy,
                })) => match cli::import::execute_import(app, &file_path, &strategy) {
                    Ok(msg) => {
                        debug!("CLI import (hot-reload): {}", msg);
                        cli::import::apply_hot_reload_side_effects(app);
                    }
                    Err(msg) => {
                        error!("CLI import failed: {}", msg);
                    }
                },
                Ok(Some(cmd)) => {
                    debug!("CLI dispatch (hot): {:?}", cmd);
                    crate::shortcuts::cli_dispatch::dispatch(app, &cmd);
                }
                Ok(None) => {
                    if !args.iter().any(|arg| arg == "--hidden") {
                        show_main_window(app);
                    }
                }
                Err(msg) => {
                    // Hot path: a live instance must survive a malformed
                    // external CLI call. Log and show the window so the
                    // user sees the app instead of nothing happening.
                    log::error!("{}", msg);
                    show_main_window(app);
                }
            }
        }));
    }

    let app = match builder
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--autostart")
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .device_event_filter(DeviceEventFilter::Never)
        .setup(exit_on_setup_error(|app| {
            let start_hidden =
                std::env::args().any(|arg| arg == "--autostart" || arg == "--hidden");
            if start_hidden {
                debug!("Starting minimized to tray (--autostart or --hidden)");
                if let Some(main_window) = app.get_webview_window("main") {
                    let _ = main_window.hide();
                }
            }

            // Re-register autostart with --autostart for users who enabled it before this update.
            if let Ok(true) = app.autolaunch().is_enabled() {
                let _ = app.autolaunch().enable();
            }

            // Early CLI detection, before heavy initialization.
            let raw_args: Vec<String> = std::env::args().collect();
            let pending_cli_action = match cli::parse_raw_args(&raw_args) {
                Ok(Some(cli::CliCommand::Import {
                    file_path,
                    strategy,
                })) => {
                    if let Some(main_window) = app.get_webview_window("main") {
                        let _ = main_window.hide();
                    }
                    match cli::import::execute_import(app.handle(), &file_path, &strategy) {
                        Ok(msg) => {
                            println!("{}", msg);
                            app.handle().exit(0);
                        }
                        Err(msg) => {
                            eprintln!("{}", msg);
                            app.handle().exit(1);
                        }
                    }
                    return Ok(());
                }
                Ok(Some(cli::CliCommand::Quit)) => {
                    if let Some(main_window) = app.get_webview_window("main") {
                        let _ = main_window.hide();
                    }
                    app.handle().exit(0);
                    return Ok(());
                }
                Ok(Some(cmd)) => Some(cmd),
                Ok(None) => None,
                Err(msg) => {
                    // Cold path: preserve the historical shell contract,
                    // print to stderr and exit non-zero so scripts detect typos.
                    eprintln!("{}", msg);
                    app.handle().exit(1);
                    return Ok(());
                }
            };

            let model =
                Arc::new(Model::new(app.handle().clone()).expect("Failed to initialize model"));
            app.manage(model);
            app.manage(AudioState::new());
            app.manage(WakeWordState::new());
            app.manage(crate::overlay::overlay::PendingFlashState::default());

            let mut s = settings::load_settings(app.handle());
            crate::utils::window_theme::apply_main_window_theme(app.handle(), &s.theme);

            #[cfg(target_os = "macos")]
            {
                use tauri::ActivationPolicy;
                let policy = if s.show_in_dock {
                    ActivationPolicy::Regular
                } else {
                    ActivationPolicy::Accessory
                };
                app.set_activation_policy(policy);
            }

            if matches!(pending_cli_action, Some(cli::CliCommand::Transcribe { .. })) {
                let verbose = std::env::args().any(|a| a == "-v" || a == "--verbose");
                log::set_max_level(if verbose {
                    log::LevelFilter::Debug
                } else {
                    log::LevelFilter::Error
                });
            } else if let Ok(level) = log::LevelFilter::from_str(&s.log_level) {
                log::set_max_level(level);
            }

            let session = crate::utils::platform::get_linux_session_type()
                .map_or("n/a", |session| session.as_str());
            info!(
                "Murmure {} started on {} {} (session: {})",
                app.package_info().version,
                std::env::consts::OS,
                std::env::consts::ARCH,
                session
            );

            // `--no-dictionary` and `--dictionary-file` only apply to `transcribe`.
            // They leave the stored dictionary untouched, skipping the migration.
            let is_transcribe =
                matches!(pending_cli_action, Some(cli::CliCommand::Transcribe { .. }));
            let no_dictionary = is_transcribe && std::env::args().any(|a| a == "--no-dictionary");
            let dictionary_file = if is_transcribe {
                let args: Vec<String> = std::env::args().collect();
                args.iter()
                    .position(|a| a == "--dictionary-file")
                    .and_then(|i| args.get(i + 1))
                    .cloned()
            } else {
                None
            };

            let dictionary = if no_dictionary {
                Vec::new()
            } else if let Some(path) = &dictionary_file {
                match std::fs::read_to_string(path) {
                    Ok(content) => content
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(str::to_string)
                        .collect(),
                    Err(e) => {
                        eprintln!("Error: cannot read --dictionary-file {}: {}", path, e);
                        app.handle().exit(1);
                        return Ok(());
                    }
                }
            } else if !s.dictionary.is_empty() {
                let dictionary_from_settings = s.dictionary.clone();
                s = settings::remove_dictionary_from_settings(app.handle(), s)?;
                dictionary::migrate_and_load(app.handle(), dictionary_from_settings)?
            } else {
                dictionary::load(app.handle())?
            };
            app.manage(Dictionary::new(dictionary.clone()));

            if let Some(cli::CliCommand::Transcribe { file_path }) = &pending_cli_action {
                if let Some(main_window) = app.get_webview_window("main") {
                    let _ = main_window.hide();
                }
                match audio::pipeline::transcribe_file_chunked(
                    app.handle(),
                    std::path::Path::new(file_path),
                ) {
                    Ok(text) if text.is_empty() => {
                        eprintln!("Transcription produced no text");
                        app.handle().exit(1);
                    }
                    Ok(text) => {
                        println!("{}", text);
                        app.handle().exit(0);
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        app.handle().exit(1);
                    }
                }
                return Ok(());
            }

            app.manage(HttpApiState::new());
            app.manage(SmartMicState::new());
            app.manage(utils::enigo_session::EnigoState::default());

            let startup_handle = app.handle().clone();
            std::thread::spawn(move || {
                // Open `/dev/uinput` before the model loads, holding the
                // engine lock so the first paste cannot race init.
                // Emits `wayland-inject-unavailable` on failure.
                #[cfg(target_os = "linux")]
                if crate::utils::platform::is_wayland_session() {
                    let state = startup_handle.state::<AudioState>();
                    let _engine_guard = state.engine.lock();
                    if let Err(e) = crate::utils::wayland_inject::init() {
                        warn!("wayland_inject init failed: {}", e);
                        use tauri::Emitter;
                        if let Err(err) = startup_handle.emit("wayland-inject-unavailable", ()) {
                            warn!("failed to emit wayland-inject-unavailable event: {}", err);
                        }
                    }
                    // Char-map failures only degrade Direct paste (chars are
                    // skipped, never pasted), they do not block setup.
                    if let Err(e) = crate::utils::wayland_xkb::init_char_map(&startup_handle) {
                        warn!("wayland_xkb init_char_map failed: {}", e);
                    }
                }

                match preload_engine(&startup_handle) {
                    Ok(_) => debug!("Transcription engine initialized and ready"),
                    Err(e) => warn!("Transcription engine will be loaded on first use: {}", e),
                }
            });

            setup_tray(app.handle())?;

            overlay::overlay::warmup_overlay(app.handle());
            if s.overlay_mode.as_str() == "always" {
                overlay::overlay::show_recording_overlay(app.handle());
            }

            init_shortcuts(app.handle().clone());

            audio::sound::init_sound_system(app.handle());

            audio::output_volume::restore_pending(app.handle());

            audio::microphone::init_mic_cache_if_needed(app.handle(), s.mic_id.clone());

            if s.api_enabled {
                let app_handle = app.handle().clone();
                let state = app_handle.state::<HttpApiState>().inner().clone();
                if let Err(e) =
                    crate::http_api::spawn_http_api_thread(app_handle.clone(), s.api_port, state)
                {
                    error!("HTTP API not started at boot: {}", e);
                    crate::http_api::notify_start_error_dialog(&app_handle, &e);
                }
            }

            if s.smartmic_enabled {
                if crate::utils::platform::is_wayland_session() {
                    debug!("Smart Mic disabled on Wayland, skipping server startup.");
                } else {
                    let app_handle = app.handle().clone();
                    let state = app_handle.state::<SmartMicState>().inner().clone();
                    crate::smartmic::spawn_smartmic_thread(
                        app_handle,
                        s.smartmic_port,
                        state,
                        Some(std::time::Duration::from_secs(2)),
                    );
                }
            }

            if s.wake_word_enabled {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    wake_word::resume_listener(&app_handle);
                });
            }

            if !is_transcribe {
                crate::utils::log_watchdog::spawn(app.handle());
            }

            if !start_hidden {
                debug!("Showing main window (manual launch)");
                show_main_window(app.handle());
            }

            // Cold-start CLI dispatch: apply the command after init so
            // the audio/llm pipelines are ready.
            if let Some(cmd) = pending_cli_action {
                debug!("CLI dispatch (cold start): {:?}", cmd);
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    crate::shortcuts::cli_dispatch::dispatch(&app_handle, &cmd);
                });
            }

            Ok(())
        }))
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                window
                    .state::<crate::shortcuts::types::ShortcutState>()
                    .set_suspended(false);
                window
                    .state::<crate::shortcuts::types::ShortcutState>()
                    .set_capturing(false);
            }
        })
        .invoke_handler(tauri::generate_handler![
            is_model_available,
            get_model_path,
            read_murmure_file,
            write_murmure_file,
            get_all_settings,
            set_show_in_dock,
            get_linux_session_type,
            get_linux_distro_info,
            is_pacman_managed,
            get_output_volume_unsupported_reason,
            dismiss_wayland_notice,
            dismiss_wayland_clipboard_fallback,
            get_recent_transcriptions,
            clear_history,
            get_record_shortcut,
            set_record_shortcut,
            set_dictionary,
            get_dictionary,
            export_dictionary,
            import_dictionary,
            get_last_transcript_shortcut,
            set_last_transcript_shortcut,
            get_command_shortcut,
            set_command_shortcut,
            get_cancel_shortcut,
            set_cancel_shortcut,
            cancel_recording,
            get_llm_mode_1_shortcut,
            set_llm_mode_1_shortcut,
            get_llm_mode_2_shortcut,
            set_llm_mode_2_shortcut,
            get_llm_mode_3_shortcut,
            set_llm_mode_3_shortcut,
            get_llm_mode_4_shortcut,
            set_llm_mode_4_shortcut,
            get_llm_transform_shortcut,
            set_llm_transform_shortcut,
            get_voice_mode_toggle_shortcut,
            set_voice_mode_toggle_shortcut,
            set_overlay_mode,
            set_overlay_position,
            set_tray_menu_labels,
            suspend_transcription,
            resume_transcription,
            start_shortcut_capture,
            stop_shortcut_capture,
            get_api_enabled,
            set_api_enabled,
            get_api_port,
            set_api_port,
            start_http_api_server,
            stop_http_api_server,
            get_http_api_status,
            set_copy_to_clipboard,
            set_auto_insert,
            set_paste_method,
            get_layout_fallback_state,
            get_usage_stats,
            set_persist_history,
            get_current_language,
            set_current_language,
            get_current_mic_id,
            set_current_mic_id,
            get_current_mic_label,
            get_mic_list,
            get_onboarding_state,
            set_onboarding_used_home_shortcut,
            set_onboarding_transcribed_outside_app,
            set_onboarding_added_dictionary_word,
            set_onboarding_congrats_dismissed,
            get_llm_connect_settings,
            set_llm_connect_settings,
            test_llm_connection,
            fetch_ollama_models,
            pull_ollama_model,
            test_remote_connection,
            fetch_remote_models,
            store_remote_api_key,
            has_remote_api_key,
            get_remote_api_key_masked,
            set_sound_enabled,
            set_sound_volume,
            set_lower_output_while_recording,
            set_output_volume_while_recording,
            set_record_mode,
            get_formatting_settings,
            set_formatting_settings,
            validate_regex,
            set_log_level,
            set_theme,
            set_keep_recordings,
            set_remove_hesitations,
            get_recordings_dir,
            open_accessibility_settings,
            check_accessibility_permission,
            get_wake_word_enabled,
            set_wake_word_enabled,
            get_wake_word_record,
            set_wake_word_record,
            get_llm_mode_wake_word,
            set_llm_mode_wake_word,
            get_wake_word_command,
            set_wake_word_command,
            get_wake_word_cancel,
            set_wake_word_cancel,
            get_wake_word_validate,
            set_wake_word_validate,
            get_wake_word_submit,
            set_wake_word_submit,
            get_silence_timeout_ms,
            set_silence_timeout_ms,
            get_auto_enter_after_wake_word,
            set_auto_enter_after_wake_word,
            get_smartmic_enabled,
            set_smartmic_enabled,
            get_smartmic_port,
            set_smartmic_port,
            start_smartmic_server,
            stop_smartmic_server,
            get_smartmic_qr_code,
            get_paired_devices,
            remove_paired_device,
            reset_smartmic_tokens,
            get_smartmic_relay_enabled,
            set_smartmic_relay_enabled,
            get_smartmic_relay_url,
            set_smartmic_relay_url,
            get_smartmic_machine_id,
            set_smartmic_machine_id,
            get_smartmic_machine_id_enabled,
            set_smartmic_machine_id_enabled,
            get_smartmic_token_ttl_hours,
            set_smartmic_token_ttl_hours,
            get_smartmic_bind_address,
            set_smartmic_bind_address,
            list_smartmic_network_interfaces,
            get_smartmic_hostname,
            get_streaming_preview,
            set_streaming_preview,
            set_overlay_size,
            set_streaming_text_settings,
            get_recording_mode,
            get_active_llm_prompt_name,
            consume_pending_mode_flash,
            consume_pending_result,
            ack_result_panel_shown,
            copy_result_text,
            set_result_panel_mode,
            set_result_panel_duration,
            set_overlay_input_region,
            hide_overlay_if_idle,
            is_transform_processing
        ])
        .build(tauri::generate_context!())
    {
        Ok(app) => app,
        Err(e) => {
            eprintln!("Fatal: failed to start Murmure: {}", e);
            error!("Fatal: failed to start Murmure: {}", e);
            std::process::exit(1);
        }
    };

    app.run(|app_handle, event| {
        // macOS: closing the window only hides it (see the
        // CloseRequested handler above). AppKit asks the delegate what
        // to do when the Dock icon is clicked with no visible window;
        // without this the click is a no-op and the only way back to
        // the UI is the tray menu or a full restart.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            show_main_window(app_handle);
        }

        // Explicit UI_DEV_DESTROY on exit, otherwise the device
        // lingers under /proc/bus/input/devices until the kernel
        // reaps us.
        if matches!(event, tauri::RunEvent::Exit) {
            #[cfg(target_os = "linux")]
            crate::utils::wayland_inject::shutdown();
            crate::utils::enigo_session::shutdown(app_handle);
            crate::smartmic::input_bridge::shutdown();
            audio::output_volume::restore_pending(app_handle);
        }
    });
}
