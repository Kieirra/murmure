use crate::audio::clean_recording::{has_speech, strip_and_record};
use crate::audio::helpers::{cleanup_recordings, ensure_recordings_dir, generate_unique_wav_name};
use crate::audio::recorder::AudioRecorder;
use crate::audio::types::{
    AudioState, RecorderStartError, RecordingMode, RecordingTrigger, SubmitKey,
};
use crate::audio::ChunkPipeline;
use crate::clipboard;
use crate::clipboard::PasteOutcome;
use crate::engine::ParakeetEngine;
use crate::model::Model;
use crate::overlay::overlay;
use anyhow::Result;
use log::{debug, error, info, warn};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

const ERROR_DISPLAY_MS: u64 = 3000;

pub fn record_audio(app: &AppHandle, mode: RecordingMode) {
    let state = app.state::<AudioState>();
    if state.recorder.lock().is_some() {
        debug!("Recorder still in use by the previous dictation; start ignored");
        return;
    }
    let my_gen = state.begin_session();
    state.set_session_active(true);
    state.set_submit_key_sent(false);
    state.set_recording_mode(mode);
    if state.get_recording_trigger() != RecordingTrigger::WakeWord {
        state.set_recording_trigger(RecordingTrigger::Keyboard);
    }
    state.set_session_trigger(state.get_recording_trigger());

    if matches!(mode, RecordingMode::Llm | RecordingMode::Command) {
        crate::llm::warmup_ollama_model_background(app, mode);
    }

    let settings = crate::settings::load_settings(app);
    let preview =
        crate::audio::chunking::PreviewLink::from_state(&state, settings.streaming_preview);
    *state.chunk_pipeline.lock() = Some(ChunkPipeline::start(app, preview));

    internal_record_audio(app, my_gen);
}

fn internal_record_audio(app: &AppHandle, my_gen: u64) {
    debug!("Starting audio recording...");
    let state = app.state::<AudioState>();

    overlay::release_overlay_for_recording(app);
    crate::audio::sound::prewarm(app);
    let prewarm_at = std::time::Instant::now();

    match start_new_recorder(app, true, my_gen, prewarm_at) {
        Ok(sample_rate) => {
            crate::overlay::tray::set_tray_recording(app);
            crate::audio::streaming::start_streaming(app, &state, sample_rate);
        }
        Err(RecorderStartError::InitFailed) => {
            state.set_session_active(false);
            notify_recording_error(app);
        }
        Err(RecorderStartError::Superseded) => {
            state.set_session_active(false);
            let _ = state.chunk_pipeline.lock().take();
            overlay::hide_overlay_if_idle(app);
            debug!("Recorder start superseded by a concurrent stop; aborted");
        }
        // Another session still owns the recorder, so it also owns the session
        // flag and the overlay: its own stop path releases both.
        Err(RecorderStartError::Busy) => {}
        Err(_) => {
            state.set_session_active(false);
            overlay::hide_overlay_if_idle(app);
        }
    }
}

fn start_new_recorder(
    app: &AppHandle,
    play_sound: bool,
    my_gen: u64,
    prewarm_at: std::time::Instant,
) -> Result<u32, RecorderStartError> {
    let state = app.state::<AudioState>();

    let recordings_dir = match ensure_recordings_dir(app) {
        Ok(dir) => dir,
        Err(e) => {
            error!("Failed to initialize recordings directory: {}", e);
            return Err(RecorderStartError::DirUnavailable);
        }
    };

    let file_name = generate_unique_wav_name();
    let file_path = recordings_dir.join(&file_name);

    // Hold the lock across check-and-install to serialize concurrent callers.
    let mut recorder_guard = state.recorder.lock();
    if state.current_session() != my_gen {
        debug!("Recorder start superseded before install; aborting");
        return Err(RecorderStartError::Superseded);
    }
    if recorder_guard.is_some() {
        debug!("Already recording");
        return Err(RecorderStartError::Busy);
    }

    let mic_open_start = std::time::Instant::now();
    let mut recorder = match AudioRecorder::new(app.clone(), &file_path) {
        Ok(recorder) => recorder,
        Err(e) => {
            error!("Failed to initialize recorder: {}", e);
            let _ = std::fs::remove_file(&file_path);
            return Err(RecorderStartError::InitFailed);
        }
    };
    let mic_open = mic_open_start.elapsed();

    if state.current_session() == my_gen {
        overlay::begin_overlay_session(app);
    }

    let beep_wait = match recorder.start(play_sound, prewarm_at) {
        Ok(beep_wait) => beep_wait,
        Err(e) => {
            error!("Failed to start recording: {}", e);
            let _ = std::fs::remove_file(&file_path);
            return Err(RecorderStartError::StartFailed);
        }
    };
    debug!(
        "Recording started (mic open {} ms, beep wait {} ms)",
        mic_open.as_millis(),
        beep_wait.as_millis()
    );

    let sample_rate = recorder.sample_rate();
    *state.current_file_name.lock() = Some(file_name);
    *recorder_guard = Some(recorder);
    Ok(sample_rate)
}

fn show_recording_notification(app: &AppHandle, event: &'static str, payload: String) {
    overlay::clear_pending_flash(app);
    overlay::show_recording_overlay(app);
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let _ = app_clone.emit(event, payload);
        std::thread::sleep(std::time::Duration::from_millis(1500));
        overlay::hide_recording_overlay(&app_clone);
    });
}

fn notify_recording_error(app: &AppHandle) {
    let s = crate::settings::load_settings(app);
    let mic_name = s.mic_label.or(s.mic_id).unwrap_or_default();
    show_recording_notification(app, "recording-error", mic_name);
}

pub fn notify_recording_limit(app: &AppHandle) {
    show_recording_notification(app, "recording-limit-reached", String::new());
}

pub fn stop_recording(app: &AppHandle) -> Option<std::path::PathBuf> {
    debug!("Stopping audio recording...");
    let state = app.state::<AudioState>();
    state.invalidate_session();
    let my_gen = state.current_session();
    let my_cancel = state.current_cancel();

    crate::audio::sound::prewarm(app);

    let post_roll = state
        .recorder
        .lock()
        .as_ref()
        .map(AudioRecorder::stop_post_roll);
    if let Some(post_roll) = post_roll {
        std::thread::sleep(post_roll);
    }

    let input_closed = {
        let mut recorder_guard = state.recorder.lock();
        match recorder_guard.as_mut() {
            Some(recorder) => {
                recorder.close_input();
                true
            }
            None => false,
        }
    };

    if input_closed {
        crate::audio::sound::play_sound(app, crate::audio::sound::Sound::StopRecording);
    }
    crate::audio::streaming::stop_streaming(&state);

    // Stopping the recorder drains the writer thread, so every chunk (including
    // the final remainder it flushes) is queued before the pipeline finalizes.
    let mut digital_silence = false;
    {
        let mut recorder_guard = state.recorder.lock();
        if let Some(recorder) = recorder_guard.as_mut() {
            if let Err(e) = recorder.stop(false) {
                error!("Failed to stop recorder: {}", e);
            }
            digital_silence = recorder.digital_silence();
        }
        *recorder_guard = None;
    }

    let pipeline = state.chunk_pipeline.lock().take();

    let file_name_opt = state.current_file_name.lock().take();
    let path = ensure_recordings_dir(app)
        .ok()
        .zip(file_name_opt)
        .map(|(dir, name)| dir.join(name));

    match (path.as_ref(), pipeline) {
        (Some(p), Some(pipeline)) => {
            debug!(
                "Audio recording stopped; file written to temporary path: {}",
                p.display()
            );
            let cancelled = finalize_chunked_session(
                app,
                &state,
                pipeline,
                p,
                my_gen,
                my_cancel,
                digital_silence,
            );
            crate::utils::memory::release_freed_memory();
            if cancelled {
                return None;
            }
        }
        _ => {
            debug!("Recording stopped (no active file or pipeline)");
            if state.current_session() == my_gen {
                state.set_session_active(false);
            }
            reset_recording_ui(app);
        }
    }

    path
}

fn finalize_chunked_session(
    app: &AppHandle,
    state: &AudioState,
    pipeline: ChunkPipeline,
    path: &std::path::Path,
    my_gen: u64,
    my_cancel: u64,
    digital_silence: bool,
) -> bool {
    let processing_started = std::time::Instant::now();
    let audio_secs = crate::audio::helpers::wav_duration_secs(path);
    let mode = state.get_recording_mode();
    let trigger = state.get_session_trigger();
    let _ = app.emit("llm-processing-start", ());
    let accumulated = pipeline.finalize();
    let _ = app.emit("llm-processing-end", ());

    let is_cancelled = || state.current_cancel() != my_cancel;
    match crate::audio::pipeline::merge_all_chunks(app, accumulated, path, mode, &is_cancelled) {
        Ok(Some(result)) => {
            let text = strip_and_record(app, state, result.text);
            let paste_outcome = write_transcription(app, &text);
            if paste_outcome == Some(PasteOutcome::Pasted) {
                submit_after_paste(app, mode);
            }
            let has_text = has_speech(&text);
            let status = match (result.llm_error.is_some(), has_text) {
                (true, _) => "llm_error",
                (false, false) => "empty",
                (false, true) => "ok",
            };
            crate::audio::helpers::log_dictation_done(
                mode.as_str(),
                trigger.as_str(),
                audio_secs,
                processing_started,
                status,
            );
            if result.llm_error.is_none() && state.current_session() == my_gen {
                overlay::show_result_panel_if_allowed(app, mode.as_str(), &text, || match mode {
                    RecordingMode::Standard | RecordingMode::Command => None,
                    RecordingMode::Llm => crate::llm::active_prompt_name(app),
                });
            }
            let mic_silent = digital_silence && !has_text;
            finish_recording_ui(app, result.llm_error, paste_outcome, mic_silent);
        }
        Ok(None) => {
            debug!("Processing cancelled, result discarded");
            if let Err(e) = std::fs::remove_file(path) {
                warn!("Failed to remove cancelled recording file: {}", e);
            }
            return true;
        }
        Err(e) => {
            error!("Finalize failed: {}", e);
            reset_recording_ui(app);
        }
    }

    // A newer session took ownership while this one was post-processing: it now
    // owns the flag and releases it on its own stop path.
    if state.current_session() == my_gen {
        state.set_session_active(false);
    }
    false
}

fn finish_recording_ui(
    app: &AppHandle,
    llm_error: Option<String>,
    paste_outcome: Option<PasteOutcome>,
    mic_silent: bool,
) {
    match (llm_error, paste_outcome, mic_silent) {
        (Some(llm_err), _, _) => {
            error!(
                "LLM processing failed, the original transcription was used: {}",
                llm_err
            );
            let _ = app.emit("llm-error", llm_err);
            reset_recording_ui_delayed(app, ERROR_DISPLAY_MS);
        }
        (None, Some(PasteOutcome::Blocked), _) => {
            let _ = app.emit("paste-blocked-elevated", ());
            reset_recording_ui_delayed(app, ERROR_DISPLAY_MS);
        }
        (None, _, true) => {
            warn!("Recording contained only digital silence");
            let _ = app.emit("mic-silent", ());
            reset_recording_ui_delayed(app, ERROR_DISPLAY_MS);
        }
        (None, _, false) => reset_recording_ui(app),
    }
}

pub fn cancel_recording(app: &AppHandle) {
    debug!("Cancelling audio recording...");
    let state = app.state::<AudioState>();
    state.invalidate_session();
    state.cancel_session();
    state.strip_word.lock().take();

    crate::audio::sound::prewarm(app);
    crate::audio::streaming::stop_streaming(&state);

    // Stop recorder without processing
    {
        let mut recorder_guard = state.recorder.lock();
        if let Some(recorder) = recorder_guard.as_mut() {
            if let Err(e) = recorder.stop(true) {
                warn!("Failed to stop recorder on cancel: {}", e);
            }
        }
        *recorder_guard = None;
    }

    // Cancel before drop: the flag suppresses any freeze-segment the worker would
    // still emit while draining the queue, preventing ghost text in a next session.
    if let Some(pipeline) = state.chunk_pipeline.lock().take() {
        pipeline.cancel();
    }

    // Remove temporary WAV file
    let file_name_opt = state.current_file_name.lock().take();
    if let Some(file_name) = file_name_opt {
        if let Ok(dir) = ensure_recordings_dir(app) {
            let path = dir.join(&file_name);
            if let Err(e) = std::fs::remove_file(&path) {
                warn!("Failed to remove cancelled recording file: {}", e);
            }
        }
    }

    state.set_session_active(false);
    let _ = app.emit("llm-processing-end", ());
    reset_recording_ui(app);
    info!("Recording cancelled by user");
}

fn reset_recording_state(app: &AppHandle) {
    let state = app.state::<AudioState>();
    let _ = app.emit("mic-level", 0.0f32);
    state.set_recording_trigger(RecordingTrigger::Keyboard);
    crate::wake_word::resume_listener(app);
}

fn reset_recording_ui(app: &AppHandle) {
    reset_recording_state(app);
    crate::overlay::tray::set_tray_idle(app);
    crate::audio::streaming::reset_overlay_preview(app);
    let s = crate::settings::load_settings(app);
    if s.overlay_mode.as_str() == "recording" && !overlay::has_pending_result() {
        overlay::hide_recording_overlay(app);
    }
}

fn reset_recording_ui_delayed(app: &AppHandle, delay_ms: u64) {
    reset_recording_state(app);
    crate::overlay::tray::set_tray_idle(app);
    crate::audio::streaming::reset_overlay_preview(app);
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        let s = crate::settings::load_settings(&app_clone);
        if s.overlay_mode.as_str() == "recording" && !overlay::has_pending_result() {
            overlay::hide_recording_overlay(&app_clone);
        }
    });
}

pub fn write_transcription(app: &AppHandle, transcription: &str) -> Option<PasteOutcome> {
    if !has_speech(transcription) {
        debug!("Empty transcription, skipping paste");
        if let Err(e) = cleanup_recordings(app) {
            warn!("Failed to cleanup recordings: {}", e);
        }
        return None;
    }

    // Wayland: hide before paste so KWin/Mutter returns focus before Ctrl+V.
    // paste_with_delay's 400 ms settle relies on millis_since_last_overlay_hide.
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            let s = crate::settings::load_settings(app);
            if s.auto_insert && s.overlay_mode.as_str() == "recording" {
                overlay::hide_recording_overlay(app);
            }
        }
    }

    let paste_outcome = clipboard::paste(transcription, app)
        .inspect_err(|e| error!("Failed to paste text: {}", e))
        .ok();

    if let Err(e) = cleanup_recordings(app) {
        warn!("Failed to cleanup recordings: {}", e);
    }

    debug!(
        "Transcription written ({} chars)",
        transcription.chars().count()
    );
    paste_outcome
}

fn submit_after_paste(app: &AppHandle, mode: RecordingMode) {
    let settings = crate::settings::load_settings(app);
    let Some(key) = auto_submit_key(&settings, mode) else {
        return;
    };
    match simulate_submit_key(app, key) {
        Ok(()) => app.state::<AudioState>().set_submit_key_sent(true),
        Err(e) => error!("Failed to send the auto submit key: {}", e),
    }
}

pub(crate) fn auto_submit_key(
    settings: &crate::settings::AppSettings,
    mode: RecordingMode,
) -> Option<SubmitKey> {
    if !settings.auto_insert || mode == RecordingMode::Command {
        return None;
    }
    match settings.auto_submit_key.as_str() {
        "enter" => Some(SubmitKey::Enter),
        "ctrl_enter" => Some(SubmitKey::CtrlEnter),
        _ => None,
    }
}

pub fn simulate_submit_key(app: &AppHandle, key: SubmitKey) -> Result<(), String> {
    std::thread::sleep(std::time::Duration::from_millis(200));
    let with_modifier = key == SubmitKey::CtrlEnter;

    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            log::debug!(
                "simulate_submit_key: Wayland path (uinput {}Enter)",
                if with_modifier { "Ctrl+" } else { "" }
            );
            return crate::utils::wayland_inject::enter(with_modifier);
        }
    }

    log::debug!("simulate_submit_key: enigo path");
    use enigo::{Direction, Key, Keyboard};
    #[cfg(target_os = "macos")]
    let modifier_key = Key::Meta;
    #[cfg(not(target_os = "macos"))]
    let modifier_key = Key::Control;

    crate::utils::enigo_session::with_enigo(app, |enigo| {
        if with_modifier {
            enigo
                .key(modifier_key, Direction::Press)
                .map_err(|e| format!("Failed to press modifier key: {}", e))?;
        }
        let enter_result = enigo
            .key(Key::Return, Direction::Click)
            .map_err(|e| format!("Failed to press Enter: {}", e));
        if with_modifier {
            enigo
                .key(modifier_key, Direction::Release)
                .map_err(|e| format!("Failed to release modifier key: {}", e))?;
        }
        enter_result
    })
}

pub fn write_last_transcription(app: &AppHandle, transcription: &str) -> Result<()> {
    match clipboard::paste_last_transcript(transcription, app) {
        Ok(PasteOutcome::Pasted) => {}
        Ok(PasteOutcome::Blocked) => overlay::notify_overlay_error(app, "paste-blocked-elevated"),
        Err(e) => error!("Failed to paste last transcription: {}", e),
    }

    debug!(
        "Last transcription written ({} chars)",
        transcription.chars().count()
    );
    Ok(())
}

pub fn preload_engine(app: &AppHandle) -> Result<()> {
    let state = app.state::<AudioState>();
    let mut engine = state.engine.lock();

    if engine.is_none() {
        let model = app.state::<Arc<Model>>();
        let model_path = model
            .get_model_path()
            .map_err(|e| anyhow::anyhow!("Failed to get model path: {}", e))?;

        let new_engine = ParakeetEngine::load_int8(&model_path, model.get_tokenizer_path())
            .map_err(|e| anyhow::anyhow!("Failed to load model: {}", e))?;

        *engine = Some(new_engine);
        crate::utils::memory::release_freed_memory();
        debug!("Model loaded and cached in memory");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AppSettings;

    fn settings_with_submit_key(key: &str) -> AppSettings {
        AppSettings {
            auto_submit_key: key.to_string(),
            ..AppSettings::default()
        }
    }

    #[test]
    fn should_press_plain_enter_when_submit_key_is_enter() {
        let settings = settings_with_submit_key("enter");

        let key = auto_submit_key(&settings, RecordingMode::Standard);

        assert_eq!(key, Some(SubmitKey::Enter));
    }

    #[test]
    fn should_add_the_modifier_when_submit_key_is_ctrl_enter() {
        let settings = settings_with_submit_key("ctrl_enter");

        let key = auto_submit_key(&settings, RecordingMode::Llm);

        assert_eq!(key, Some(SubmitKey::CtrlEnter));
    }

    #[test]
    fn should_not_submit_when_submit_key_is_off() {
        let settings = settings_with_submit_key("off");

        let key = auto_submit_key(&settings, RecordingMode::Standard);

        assert_eq!(key, None);
    }

    #[test]
    fn should_not_submit_when_recording_is_a_command() {
        let settings = settings_with_submit_key("enter");

        let key = auto_submit_key(&settings, RecordingMode::Command);

        assert_eq!(key, None);
    }

    #[test]
    fn should_not_submit_when_auto_insert_is_disabled() {
        let settings = AppSettings {
            auto_insert: false,
            ..settings_with_submit_key("enter")
        };

        let key = auto_submit_key(&settings, RecordingMode::Standard);

        assert_eq!(key, None);
    }
}
