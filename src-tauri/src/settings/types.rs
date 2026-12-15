use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PasteMethod {
    #[default]
    #[serde(alias = "CtrlV")]
    CtrlV,
    #[serde(alias = "CtrlShiftV")]
    CtrlShiftV,
    #[serde(alias = "Direct")]
    Direct,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct OnboardingState {
    pub used_home_shortcut: bool,
    pub transcribed_outside_app: bool,
    pub added_dictionary_word: bool,
    pub congrats_dismissed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AppSettings {
    pub record_shortcut: String,
    pub last_transcript_shortcut: String,
    pub command_shortcut: String,
    pub llm_mode_1_shortcut: String,
    pub llm_mode_2_shortcut: String,
    pub llm_mode_3_shortcut: String,
    pub llm_mode_4_shortcut: String,
    pub llm_transform_1_shortcut: String,
    pub llm_transform_2_shortcut: String,
    pub llm_transform_3_shortcut: String,
    pub llm_transform_4_shortcut: String,
    pub voice_mode_toggle_shortcut: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dictionary: Vec<String>,
    pub record_mode: String, // "hold_or_toggle" | "push_to_talk" | "toggle_to_talk"
    pub overlay_mode: String, // "hidden" | "recording" | "always"
    pub overlay_position: String, // "top" | "bottom"
    pub api_enabled: bool,
    pub api_port: u16,
    pub copy_to_clipboard: bool, // Keeps transcription in clipboard after recording finishes
    pub paste_method: PasteMethod,
    pub auto_insert: bool,
    pub auto_submit_key: String,
    pub persist_history: bool, // Persists last 5 transcriptions to disk
    pub language: String,      // UI language code (e.g., "en", "fr")
    pub sound_enabled: bool,
    pub sound_volume: u8,
    pub lower_output_while_recording: bool,
    pub output_volume_while_recording: u8,
    pub onboarding: OnboardingState,
    pub cancel_shortcut: String,
    pub mic_id: Option<String>,
    pub mic_label: Option<String>, // Persisted so the disconnected-mic UI can still show a friendly name
    pub log_level: String,         // "info" | "debug" | "trace" | "warn" | "error"
    // Debug aid: keep the recorded WAV files in the system temp dir after
    // transcription instead of deleting them.
    pub keep_recordings: bool,
    pub wake_word_enabled: bool,
    pub wake_word_record: String,
    pub wake_word_command: String,
    pub wake_word_cancel: String,
    pub wake_word_validate: String,
    pub wake_word_submit: String,
    pub silence_timeout_ms: u64,
    pub show_in_dock: bool,
    pub smartmic_enabled: bool,
    pub smartmic_port: u16,
    pub smartmic_relay_enabled: bool, // Relay URL is ignored when false
    pub smartmic_relay_url: Option<String>, // e.g. "https://smartmic.hospital.com"
    pub smartmic_machine_id_enabled: bool, // Gates inclusion of machine_id in the relay URL
    pub smartmic_machine_id: Option<String>,
    pub smartmic_token_ttl_hours: Option<u64>, // None or 0 means infinite
    pub smartmic_bind_address: Option<String>, // None means auto-detect
    pub streaming_preview: bool,
    pub overlay_size: String, // "small" | "medium" | "large"
    pub streaming_text_width: u32,
    pub streaming_font_size: u32,
    pub streaming_max_lines: u32,
    pub result_panel_mode: String, // "off" | "command" | "command_llm" | "all"
    pub result_panel_duration_secs: u64,
    pub remove_hesitations: bool,
    // Linux only. Persists the user's dismissal of `WaylandModeNotice`
    // so the onboarding banner does not reappear on next launch.
    pub wayland_notice_dismissed: bool,
    // Linux only. Persists the user's dismissal of the Wayland clipboard
    // fallback onboarding card (manual Ctrl+V hint when auto-paste fails).
    pub wayland_clipboard_fallback_dismissed: bool,
    pub theme: String,
    pub check_updates_on_launch: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            record_shortcut: "ctrl+space".to_string(),
            last_transcript_shortcut: "ctrl+shift+space".to_string(),
            command_shortcut: "ctrl+shift+x".to_string(),
            llm_mode_1_shortcut: "ctrl+shift+1".to_string(),
            llm_mode_2_shortcut: "ctrl+shift+2".to_string(),
            llm_mode_3_shortcut: "ctrl+shift+3".to_string(),
            llm_mode_4_shortcut: "ctrl+shift+4".to_string(),
            llm_transform_1_shortcut: "ctrl+alt+shift+1".to_string(),
            llm_transform_2_shortcut: "ctrl+alt+shift+2".to_string(),
            llm_transform_3_shortcut: "ctrl+alt+shift+3".to_string(),
            llm_transform_4_shortcut: "ctrl+alt+shift+4".to_string(),
            voice_mode_toggle_shortcut: "ctrl+shift+0".to_string(),
            dictionary: Vec::new(),
            // Wayland CLI mode binds shortcuts at the OS level, so Murmure receives no key-release events. Push-to-talk and the hybrid mode are impossible.
            record_mode: {
                #[cfg(target_os = "linux")]
                {
                    if crate::utils::platform::is_wayland_session() {
                        "toggle_to_talk".to_string()
                    } else {
                        "hold_or_toggle".to_string()
                    }
                }
                #[cfg(not(target_os = "linux"))]
                {
                    "hold_or_toggle".to_string()
                }
            },
            // gtk-layer-shell handles focus/positioning only on wlr-layer-shell
            // compositors. Mutter (GNOME) and Muffin (Cinnamon) lack it, so the
            // Tauri fallback misplaces the overlay and steals focus there.
            overlay_mode: {
                #[cfg(target_os = "linux")]
                {
                    if crate::utils::platform::is_wayland_session()
                        && (!crate::utils::platform::is_portal_reliable_desktop()
                            || !crate::overlay::layer_shell::is_available())
                    {
                        "hidden".to_string()
                    } else {
                        "recording".to_string()
                    }
                }
                #[cfg(not(target_os = "linux"))]
                {
                    "recording".to_string()
                }
            },
            overlay_position: "bottom".to_string(),
            api_enabled: false,
            api_port: 4800,
            // Default to true on Wayland so transcriptions remain accessible
            // via manual Ctrl+V when enigo's key injection cannot reach native
            // Wayland apps. Users remain free to disable it.
            copy_to_clipboard: {
                #[cfg(target_os = "linux")]
                {
                    crate::utils::platform::is_wayland_session()
                }
                #[cfg(not(target_os = "linux"))]
                {
                    false
                }
            },
            paste_method: PasteMethod::default(),
            auto_insert: true,
            auto_submit_key: "off".to_string(),
            persist_history: false,
            language: "default".to_string(),
            sound_enabled: true,
            sound_volume: 50,
            lower_output_while_recording: false,
            output_volume_while_recording: 50,
            onboarding: OnboardingState::default(),
            cancel_shortcut: "ctrl+backspace".to_string(),
            mic_id: None,
            mic_label: None,
            log_level: "info".to_string(),
            keep_recordings: false,
            wake_word_enabled: false,
            wake_word_record: "ok alix".to_string(),
            wake_word_command: "alix command".to_string(),
            wake_word_cancel: "alix cancel".to_string(),
            wake_word_validate: "alix validate".to_string(),
            wake_word_submit: "thank you alix".to_string(),
            silence_timeout_ms: 1500,
            show_in_dock: true,
            smartmic_enabled: false,
            smartmic_port: 4801,
            smartmic_relay_enabled: false,
            smartmic_relay_url: None,
            smartmic_machine_id_enabled: false,
            smartmic_machine_id: None,
            smartmic_token_ttl_hours: None,
            smartmic_bind_address: None,
            streaming_preview: true,
            overlay_size: "small".to_string(),
            streaming_text_width: 450,
            streaming_font_size: 11,
            streaming_max_lines: 5,
            result_panel_mode: "command".to_string(),
            result_panel_duration_secs: 5,
            remove_hesitations: false,
            wayland_notice_dismissed: false,
            wayland_clipboard_fallback_dismissed: false,
            theme: "dark".to_string(),
            check_updates_on_launch: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_shortcut_survives_serde_round_trip() {
        let settings = AppSettings {
            record_shortcut: String::new(),
            ..Default::default()
        };

        let json = serde_json::to_string(&settings).unwrap();
        let parsed: AppSettings = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.record_shortcut, "");
    }
}
