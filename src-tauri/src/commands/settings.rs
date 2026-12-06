use crate::overlay::overlay::{MAX_RESULT_PANEL_SECS, MIN_RESULT_PANEL_SECS};
use crate::settings::AppSettings;
use serde::Serialize;
use tauri::{command, AppHandle, Emitter, Manager};

#[command]
pub fn get_all_settings(app: AppHandle) -> Result<AppSettings, String> {
    Ok(crate::settings::load_settings(&app))
}

#[command]
pub fn get_current_language(app: AppHandle) -> Result<String, String> {
    let s = crate::settings::load_settings(&app);
    Ok(s.language)
}

#[command]
pub fn set_current_language(app: AppHandle, lang: String) -> Result<(), String> {
    const SUPPORTED_LANGUAGES: &[&str] = &["default", "en", "fr", "de", "es", "it", "pt", "pl"];

    if !SUPPORTED_LANGUAGES.contains(&lang.as_str()) {
        return Err(format!("Unsupported language code: {}", lang));
    }

    let mut s = crate::settings::load_settings(&app);
    s.language = lang;
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn get_current_mic_id(app: AppHandle) -> Result<Option<String>, String> {
    let s = crate::settings::load_settings(&app);
    Ok(s.mic_id)
}

#[command]
pub fn set_current_mic_id(
    app: AppHandle,
    mic_id: Option<String>,
    mic_label: Option<String>,
) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.mic_id = mic_id.clone();
    s.mic_label = mic_label;
    crate::settings::save_settings(&app, &s)?;
    crate::audio::microphone::update_mic_cache(&app, mic_id);
    Ok(())
}

#[command]
pub fn get_current_mic_label(app: AppHandle) -> Result<Option<String>, String> {
    let s = crate::settings::load_settings(&app);
    Ok(s.mic_label)
}

#[command]
pub fn get_mic_list() -> Result<Vec<crate::audio::types::MicInfo>, String> {
    let mic_list = crate::audio::microphone::get_mic_list();
    Ok(mic_list)
}

#[command]
pub fn set_sound_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.sound_enabled = enabled;
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_sound_volume(app: AppHandle, percent: u8) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.sound_volume = percent.clamp(
        crate::audio::sound::MIN_SOUND_VOLUME_PERCENT,
        crate::audio::sound::MAX_SOUND_VOLUME_PERCENT,
    );
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_lower_output_while_recording(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.lower_output_while_recording = enabled;
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_check_updates_on_launch(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.check_updates_on_launch = enabled;
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_auto_submit_key(app: AppHandle, key: String) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.auto_submit_key = crate::settings::normalize_auto_submit_key(&key).to_string();
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_output_volume_while_recording(app: AppHandle, percent: u8) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.output_volume_while_recording = percent.min(crate::audio::output_volume::MAX_LOWERED_PERCENT);
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_keep_recordings(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.keep_recordings = enabled;
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_remove_hesitations(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.remove_hesitations = enabled;
    crate::settings::save_settings(&app, &s)
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ResultPanelSettings {
    duration_secs: u64,
}

fn emit_result_panel_duration(app: &AppHandle, duration_secs: u64) {
    if let Some(window) = app.get_webview_window("recording_overlay") {
        let payload = ResultPanelSettings { duration_secs };
        let _ = window.emit("result-panel-settings-changed", &payload);
    }
}

#[command]
pub fn set_result_panel_mode(app: AppHandle, mode: String) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.result_panel_mode = crate::settings::normalize_result_panel_mode(&mode).to_string();
    crate::settings::save_settings(&app, &s)
}

#[command]
pub fn set_result_panel_duration(app: AppHandle, secs: u64) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.result_panel_duration_secs = secs.clamp(MIN_RESULT_PANEL_SECS, MAX_RESULT_PANEL_SECS);
    let res = crate::settings::save_settings(&app, &s);
    emit_result_panel_duration(&app, s.result_panel_duration_secs);
    res
}

#[command]
pub fn get_recordings_dir(app: AppHandle) -> Result<String, String> {
    crate::audio::helpers::ensure_recordings_dir(&app)
        .map(|dir| dir.to_string_lossy().into_owned())
        .map_err(|e| e.to_string())
}

#[command]
pub fn set_log_level(app: AppHandle, level: String) -> Result<(), String> {
    let valid_levels = ["off", "error", "warn", "info", "debug", "trace"];
    if !valid_levels.contains(&level.to_lowercase().as_str()) {
        return Err(format!("Invalid log level: {}", level));
    }

    let mut s = crate::settings::load_settings(&app);
    s.log_level = level.clone();
    crate::settings::save_settings(&app, &s)?;

    if let Ok(level_filter) = std::str::FromStr::from_str(&level) {
        log::set_max_level(level_filter);
    }

    Ok(())
}

#[command]
pub fn set_theme(app: AppHandle, theme: String) -> Result<(), String> {
    const SUPPORTED_THEMES: &[&str] = &["system", "dark", "light"];

    if !SUPPORTED_THEMES.contains(&theme.as_str()) {
        return Err(format!("Unsupported theme: {}", theme));
    }

    let mut s = crate::settings::load_settings(&app);
    s.theme = theme;
    crate::settings::save_settings(&app, &s)?;
    crate::utils::window_theme::apply_main_window_theme(&app, &s.theme);
    let _ = app.emit("theme-changed", &s.theme);
    Ok(())
}

#[command]
pub fn set_show_in_dock(app: AppHandle, show: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(&app);
    s.show_in_dock = show;
    crate::settings::save_settings(&app, &s)
}
