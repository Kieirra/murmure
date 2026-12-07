use std::path::Path;

use log::debug;
use tauri::{AppHandle, Emitter, Manager};

use super::types::{ImportStrategy, MurmureExportData};
use crate::dictionary::Dictionary;
use crate::formatting_rules::types::FormattingSettings;
use crate::llm::types::LLMConnectSettings;

const MAX_SUPPORTED_VERSION: u32 = 1;
const MAX_LLM_MODES: usize = 4;

fn validate_extension(file_path: &str) -> Result<(), String> {
    let path = Path::new(file_path);
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("murmure") => Ok(()),
        _ => Err("Error: File must have a .murmure extension.".to_string()),
    }
}

fn category_display_name(key: &str) -> &str {
    match key {
        "settings" => "System Settings",
        "shortcuts" => "Shortcuts",
        "voice_mode" => "Voice Mode",
        "smartmic" => "SmartMic",
        "formatting_rules" => "Formatting Rules",
        "llm_connect" => "Prompt Mode",
        "dictionary" => "Dictionary",
        _ => key,
    }
}

pub fn execute_import(
    app: &AppHandle,
    file_path: &str,
    strategy: &ImportStrategy,
) -> Result<String, String> {
    validate_extension(file_path)?;

    let content = std::fs::read_to_string(file_path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("Error: File not found: {}", file_path),
        std::io::ErrorKind::PermissionDenied => {
            format!("Error: Permission denied: {}", file_path)
        }
        _ => format!("Error: Failed to read file: {}", e),
    })?;

    let data = parse_export(&content)?;

    if data.version > MAX_SUPPORTED_VERSION {
        return Err(format!(
            "Error: Unsupported file version ({}). Maximum supported: {}.",
            data.version, MAX_SUPPORTED_VERSION
        ));
    }

    let mut imported_categories: Vec<&str> = Vec::new();

    let has_settings = data.categories.settings.is_some();
    let has_shortcuts = data.categories.shortcuts.is_some();
    let has_voice_mode = data.categories.voice_mode.is_some();
    let has_smartmic = data.categories.smartmic.is_some();

    if has_settings || has_shortcuts || has_voice_mode || has_smartmic {
        let mut current = crate::settings::load_settings(app);

        if let Some(ref s) = data.categories.settings {
            current.record_mode = s.record_mode.clone();
            current.overlay_mode = s.overlay_mode.clone();
            current.overlay_position = s.overlay_position.clone();
            current.api_enabled = s.api_enabled;
            current.api_port = s.api_port;
            current.copy_to_clipboard = s.copy_to_clipboard;
            current.paste_method = s.paste_method.clone();
            current.auto_insert = s.auto_insert;
            current.auto_submit_key =
                crate::settings::normalize_auto_submit_key(&s.auto_submit_key).to_string();
            current.persist_history = s.persist_history;
            current.language = s.language.clone();
            current.sound_enabled = s.sound_enabled;
            current.sound_volume = s.sound_volume;
            current.lower_output_while_recording = s.lower_output_while_recording;
            current.output_volume_while_recording = s.output_volume_while_recording;
            current.log_level = s.log_level.clone();
            current.show_in_dock = s.show_in_dock;
            current.streaming_preview = s.streaming_preview;
            current.overlay_size = s.overlay_size.clone();
            current.streaming_text_width = s.streaming_text_width;
            current.streaming_font_size = s.streaming_font_size;
            current.streaming_max_lines = s.streaming_max_lines;
            current.result_panel_mode =
                crate::settings::normalize_result_panel_mode(&s.result_panel_mode).to_string();
            current.result_panel_duration_secs = s.result_panel_duration_secs;
            current.check_updates_on_launch = s.check_updates_on_launch;
            if let Some(ref theme) = s.theme {
                current.theme = crate::settings::normalize_theme(theme).to_string();
            }
            imported_categories.push("settings");
        }

        if let Some(ref sc) = data.categories.shortcuts {
            current.record_shortcut = sc.record_shortcut.clone();
            current.last_transcript_shortcut = sc.last_transcript_shortcut.clone();
            current.command_shortcut = sc.command_shortcut.clone();
            current.llm_mode_1_shortcut = sc.llm_mode_1_shortcut.clone();
            current.llm_mode_2_shortcut = sc.llm_mode_2_shortcut.clone();
            current.llm_mode_3_shortcut = sc.llm_mode_3_shortcut.clone();
            current.llm_mode_4_shortcut = sc.llm_mode_4_shortcut.clone();
            current.llm_transform_1_shortcut = sc.llm_transform_1_shortcut.clone();
            current.llm_transform_2_shortcut = sc.llm_transform_2_shortcut.clone();
            current.llm_transform_3_shortcut = sc.llm_transform_3_shortcut.clone();
            current.llm_transform_4_shortcut = sc.llm_transform_4_shortcut.clone();
            current.voice_mode_toggle_shortcut = sc.voice_mode_toggle_shortcut.clone();
            current.cancel_shortcut = sc.cancel_shortcut.clone();
            imported_categories.push("shortcuts");
        }

        if let Some(ref vm) = data.categories.voice_mode {
            current.wake_word_enabled = vm.wake_word_enabled;
            current.wake_word_record = vm.wake_word_record.clone();
            current.wake_word_command = vm.wake_word_command.clone();
            current.wake_word_cancel = vm.wake_word_cancel.clone();
            current.wake_word_validate = vm.wake_word_validate.clone();
            current.wake_word_submit = vm.wake_word_submit.clone();
            current.silence_timeout_ms = vm.silence_timeout_ms;
            imported_categories.push("voice_mode");
        }

        if let Some(ref sm) = data.categories.smartmic {
            current.smartmic_enabled = sm.smartmic_enabled;
            current.smartmic_port = sm.smartmic_port;
            current.smartmic_relay_enabled = sm.smartmic_relay_enabled;
            current.smartmic_relay_url = sm.smartmic_relay_url.clone();
            current.smartmic_machine_id_enabled = sm.smartmic_machine_id_enabled;
            current.smartmic_machine_id = sm.smartmic_machine_id.clone();
            current.smartmic_token_ttl_hours = sm.smartmic_token_ttl_hours;
            current.smartmic_bind_address = sm.smartmic_bind_address.clone();
            imported_categories.push("smartmic");
        }

        crate::settings::save_settings(app, &current)?;
    }

    if let Some(ref imported) = data.categories.formatting_rules {
        apply_formatting_rules(app, imported, strategy)?;
        imported_categories.push("formatting_rules");
    }

    if let Some(ref imported) = data.categories.llm_connect {
        let raw = serde_json::from_str::<serde_json::Value>(&content).ok();
        let imported_json = raw
            .as_ref()
            .and_then(|value| value.pointer("/categories/llm_connect"));
        apply_llm_connect(app, imported, imported_json, strategy)?;
        imported_categories.push("llm_connect");
    }

    if let Some(ref imported) = data.categories.dictionary {
        apply_dictionary(app, &imported.words(), strategy)?;
        imported_categories.push("dictionary");
    }

    // Wayland onboarding flags are environment-specific (not part of the config payload),
    // so importing must always re-show those cards. Auto-complete the main onboarding for
    // returning users who already mastered the app on another machine.
    if !imported_categories.is_empty() {
        let mut s = crate::settings::load_settings(app);
        let mut dirty = false;

        if s.wayland_notice_dismissed {
            s.wayland_notice_dismissed = false;
            dirty = true;
        }
        if s.wayland_clipboard_fallback_dismissed {
            s.wayland_clipboard_fallback_dismissed = false;
            dirty = true;
        }
        if !s.onboarding.congrats_dismissed {
            s.onboarding.used_home_shortcut = true;
            s.onboarding.transcribed_outside_app = true;
            s.onboarding.added_dictionary_word = true;
            s.onboarding.congrats_dismissed = true;
            dirty = true;
        }

        if dirty {
            let _ = crate::settings::save_settings(app, &s);
        }
    }

    if imported_categories.is_empty() {
        return Ok(
            "Configuration imported successfully.\nNo categories found in file.".to_string(),
        );
    }

    let display_names: Vec<&str> = imported_categories
        .iter()
        .map(|k| category_display_name(k))
        .collect();

    Ok(format!(
        "Configuration imported successfully.\nUpdated: {}.",
        display_names.join(", ")
    ))
}

fn parse_export(content: &str) -> Result<MurmureExportData, String> {
    let invalid_format = |_| "Error: Invalid file format.".to_string();
    let mut raw: serde_json::Value = serde_json::from_str(content).map_err(invalid_format)?;
    if let Some(settings) = raw.pointer_mut("/categories/settings") {
        crate::settings::migrate_legacy_paste_method(settings);
    }
    serde_json::from_value(raw).map_err(invalid_format)
}

fn apply_formatting_rules(
    app: &AppHandle,
    imported: &FormattingSettings,
    strategy: &ImportStrategy,
) -> Result<(), String> {
    match strategy {
        ImportStrategy::Replace => {
            crate::formatting_rules::save(app, imported)?;
        }
        ImportStrategy::Merge => {
            let current = crate::formatting_rules::load(app)?;

            let mut merged_rules = current.rules;
            for imported_rule in &imported.rules {
                if let Some(idx) = merged_rules.iter().position(|r| r.id == imported_rule.id) {
                    merged_rules[idx] = imported_rule.clone();
                } else {
                    merged_rules.push(imported_rule.clone());
                }
            }

            let merged = FormattingSettings {
                built_in: imported.built_in.clone(),
                rules: merged_rules,
            };
            crate::formatting_rules::save(app, &merged)?;
        }
    }
    Ok(())
}

fn apply_llm_connect(
    app: &AppHandle,
    imported: &LLMConnectSettings,
    imported_json: Option<&serde_json::Value>,
    strategy: &ImportStrategy,
) -> Result<(), String> {
    let has_command_key = imported_json.is_some_and(|value| value.get("command").is_some());
    let has_enabled_key = imported_json.is_some_and(|value| value.get("enabled").is_some());
    let has_reasoning_effort_key =
        imported_json.is_some_and(|value| value.get("remote_reasoning_effort").is_some());
    let mut imported = imported.clone();
    crate::llm::helpers::migrate_missing_keys(&mut imported, imported_json);

    match strategy {
        ImportStrategy::Replace => {
            let mut settings = imported;
            settings.model = String::new();
            settings.prompt = String::new();
            crate::llm::helpers::save_llm_connect_settings(app, &settings)?;
        }
        ImportStrategy::Merge => {
            let current = crate::llm::helpers::load_llm_connect_settings(app);

            let existing_names: Vec<String> = current
                .modes
                .iter()
                .map(|m| m.name.to_lowercase())
                .collect();

            let mut merged_modes = current.modes.clone();
            for mode in &imported.modes {
                if existing_names.contains(&mode.name.to_lowercase()) {
                    continue;
                }
                if merged_modes.len() >= MAX_LLM_MODES {
                    break;
                }
                merged_modes.push(mode.clone());
            }

            let url = if imported.url.is_empty() {
                current.url.clone()
            } else {
                imported.url.clone()
            };

            let remote_url = if imported.remote_url.is_empty() {
                current.remote_url.clone()
            } else {
                imported.remote_url.clone()
            };

            let remote_reasoning_effort = merge_reasoning_effort(
                &current.remote_reasoning_effort,
                &imported.remote_reasoning_effort,
                has_reasoning_effort_key,
            );

            let command = if has_command_key {
                imported.command.clone()
            } else {
                current.command.clone()
            };

            let settings = LLMConnectSettings {
                url,
                model: current.model.clone(),
                prompt: current.prompt.clone(),
                modes: merged_modes,
                active_mode_index: current.active_mode_index,
                onboarding_completed: imported.onboarding_completed,
                enabled: merge_enabled(current.enabled, &imported, has_enabled_key),
                remote_url,
                remote_privacy_acknowledged: imported.remote_privacy_acknowledged,
                remote_reasoning_effort,
                command,
            };
            crate::llm::helpers::save_llm_connect_settings(app, &settings)?;
        }
    }
    Ok(())
}

/// An imported empty value means "server default" and must replace the local
/// value. Only a missing key keeps the local value.
fn merge_reasoning_effort(current: &str, imported: &str, has_key: bool) -> String {
    if has_key {
        imported.to_string()
    } else {
        current.to_string()
    }
}

fn merge_enabled(current: bool, imported: &LLMConnectSettings, has_enabled_key: bool) -> bool {
    match (has_enabled_key, imported.modes.is_empty()) {
        (false, true) => current,
        _ => imported.enabled,
    }
}

fn apply_dictionary(
    app: &AppHandle,
    imported: &[String],
    strategy: &ImportStrategy,
) -> Result<(), String> {
    match strategy {
        ImportStrategy::Replace => {
            crate::dictionary::store::save(app, imported)?;
        }
        ImportStrategy::Merge => {
            let current = crate::dictionary::store::load(app)?;
            let merged = merge_dictionaries(&current, imported);
            crate::dictionary::store::save(app, &merged)?;
        }
    }
    Ok(())
}

fn merge_dictionaries(current: &[String], imported: &[String]) -> Vec<String> {
    let mut merged = current.to_vec();
    for word in imported {
        if !merged.iter().any(|k| k.eq_ignore_ascii_case(word)) {
            merged.push(word.clone());
        }
    }
    merged
}

pub fn apply_hot_reload_side_effects(app: &AppHandle) {
    crate::shortcuts::init_shortcuts(app.clone());

    let settings = crate::settings::load_settings(app);

    if settings.overlay_mode.as_str() == "always" {
        crate::overlay::overlay::show_recording_overlay(app);
    } else {
        crate::overlay::overlay::hide_recording_overlay(app);
    }

    crate::overlay::overlay::update_overlay_position(app);

    if let Ok(level) = settings.log_level.parse::<log::LevelFilter>() {
        log::set_max_level(level);
    }

    crate::utils::window_theme::apply_main_window_theme(app, &settings.theme);

    let llm_settings = crate::llm::helpers::load_llm_connect_settings(app);
    let _ = app.emit("llm-settings-updated", &llm_settings);

    crate::llm::helpers::restart_wake_word_if_active(app);

    match crate::dictionary::store::load(app) {
        Ok(dict) => {
            let dictionary_state = app.state::<Dictionary>();
            dictionary_state.set(dict);
            let _ = app.emit("dictionary:updated", ());
        }
        Err(e) => {
            log::warn!("Failed to reload dictionary after CLI import: {}", e);
        }
    }

    let _ = app.emit("config-imported", ());

    debug!("Hot-reload side effects applied after CLI import");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::PasteMethod;

    #[test]
    fn test_validate_extension_valid() {
        assert!(validate_extension("/tmp/config.murmure").is_ok());
        assert!(validate_extension("C:\\config\\standard.murmure").is_ok());
    }

    #[test]
    fn test_validate_extension_invalid() {
        let result = validate_extension("/tmp/config.json");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("File must have a .murmure extension"));
    }

    #[test]
    fn test_validate_extension_no_extension() {
        let result = validate_extension("/tmp/config");
        assert!(result.is_err());
    }

    #[test]
    fn test_merge_dictionaries_new_word() {
        let current = vec!["Kubernetes".to_string()];
        let imported = vec!["Docker".to_string()];

        let merged = merge_dictionaries(&current, &imported);
        assert_eq!(merged.len(), 2);
        assert!(merged.contains(&"Kubernetes".to_string()));
        assert!(merged.contains(&"Docker".to_string()));
    }

    #[test]
    fn test_merge_dictionaries_case_insensitive() {
        let current = vec!["Kubernetes".to_string()];
        let imported = vec!["kubernetes".to_string()];

        let merged = merge_dictionaries(&current, &imported);
        // The existing casing wins, the case-variant duplicate is dropped.
        assert_eq!(merged, vec!["Kubernetes".to_string()]);
    }

    #[test]
    fn test_merge_dictionaries_empty_current() {
        let current: Vec<String> = Vec::new();
        let imported = vec!["Docker".to_string()];

        let merged = merge_dictionaries(&current, &imported);
        assert_eq!(merged.len(), 1);
        assert!(merged.contains(&"Docker".to_string()));
    }

    #[test]
    fn test_merge_dictionaries_empty_imported() {
        let current = vec!["Kubernetes".to_string()];
        let imported: Vec<String> = Vec::new();

        let merged = merge_dictionaries(&current, &imported);
        assert_eq!(merged, vec!["Kubernetes".to_string()]);
    }

    fn imported_with_modes(enabled: bool) -> LLMConnectSettings {
        LLMConnectSettings {
            enabled,
            modes: vec![crate::llm::types::LLMMode {
                name: "General".to_string(),
                prompt: String::new(),
                model: String::new(),
                provider: Default::default(),
                wake_word: String::new(),
            }],
            ..Default::default()
        }
    }

    #[test]
    fn test_merge_enabled_keeps_current_without_key_and_modes() {
        let imported = LLMConnectSettings::default();
        assert!(merge_enabled(true, &imported, false));
    }

    #[test]
    fn test_merge_enabled_uses_imported_when_key_present() {
        let imported = LLMConnectSettings::default();
        assert!(!merge_enabled(true, &imported, true));
    }

    #[test]
    fn test_merge_enabled_uses_imported_when_modes_present() {
        assert!(!merge_enabled(true, &imported_with_modes(false), false));
        assert!(merge_enabled(false, &imported_with_modes(true), false));
    }

    #[test]
    fn test_parse_export_migrates_legacy_none_paste_method() {
        let content = r#"{
            "version": 1,
            "app_version": "1.0.0",
            "exported_at": "2026-01-01T00:00:00Z",
            "categories": { "settings": { "paste_method": "none", "copy_to_clipboard": true } }
        }"#;

        let settings = parse_export(content).unwrap().categories.settings.unwrap();

        assert_eq!(settings.paste_method, PasteMethod::CtrlV);
        assert!(!settings.auto_insert);
        assert!(settings.copy_to_clipboard);
    }

    #[test]
    fn test_merge_reasoning_effort_keeps_current_without_key() {
        assert_eq!(merge_reasoning_effort("none", "", false), "none");
    }

    #[test]
    fn test_merge_reasoning_effort_empty_value_restores_server_default() {
        assert_eq!(merge_reasoning_effort("none", "", true), "");
    }

    #[test]
    fn test_merge_reasoning_effort_uses_imported_value() {
        assert_eq!(merge_reasoning_effort("", "none", true), "none");
    }

    #[test]
    fn test_category_display_name() {
        assert_eq!(category_display_name("settings"), "System Settings");
        assert_eq!(category_display_name("shortcuts"), "Shortcuts");
        assert_eq!(
            category_display_name("formatting_rules"),
            "Formatting Rules"
        );
        assert_eq!(category_display_name("llm_connect"), "Prompt Mode");
        assert_eq!(category_display_name("dictionary"), "Dictionary");
        assert_eq!(category_display_name("unknown"), "unknown");
    }

    #[test]
    fn should_import_voice_mode_when_old_file_has_the_removed_auto_enter_field() {
        let content = r#"{
            "version": 1,
            "app_version": "1.0.0",
            "exported_at": "2026-01-01T00:00:00Z",
            "categories": {
                "voice_mode": { "auto_enter_after_wake_word": true, "silence_timeout_ms": 2500 }
            }
        }"#;

        let voice_mode = parse_export(content)
            .unwrap()
            .categories
            .voice_mode
            .unwrap();

        assert_eq!(voice_mode.silence_timeout_ms, 2500);
    }

    #[test]
    fn should_use_defaults_for_update_check_and_submit_key_when_old_file_lacks_them() {
        let content = r#"{
            "version": 1,
            "app_version": "1.0.0",
            "exported_at": "2026-01-01T00:00:00Z",
            "categories": { "settings": { "copy_to_clipboard": true } }
        }"#;

        let settings = parse_export(content).unwrap().categories.settings.unwrap();

        assert!(settings.check_updates_on_launch);
        assert_eq!(settings.auto_submit_key, "off");
    }
}
