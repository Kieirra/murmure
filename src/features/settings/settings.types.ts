export interface SystemSettings {
    record_mode: string;
    overlay_mode: string;
    overlay_position: string;
    api_enabled: boolean;
    api_port: number;
    copy_to_clipboard: boolean;
    paste_method: string;
    auto_insert: boolean;
    auto_submit_key: 'off' | 'enter' | 'ctrl_enter';
    persist_history: boolean;
    language: string;
    sound_enabled: boolean;
    sound_volume: number;
    lower_output_while_recording: boolean;
    output_volume_while_recording: number;
    log_level: string;
    keep_recordings: boolean;
    show_in_dock: boolean;
    streaming_preview: boolean;
    overlay_size: string;
    streaming_text_width: number;
    streaming_font_size: number;
    streaming_max_lines: number;
    result_panel_mode: string;
    result_panel_duration_secs: number;
    remove_hesitations: boolean;
    wayland_notice_dismissed: boolean;
    wayland_clipboard_fallback_dismissed: boolean;
    theme: string;
    check_updates_on_launch: boolean;
}

export interface ShortcutSettings {
    record_shortcut: string;
    last_transcript_shortcut: string;
    command_shortcut: string;
    llm_mode_1_shortcut: string;
    llm_mode_2_shortcut: string;
    llm_mode_3_shortcut: string;
    llm_mode_4_shortcut: string;
    llm_transform_1_shortcut: string;
    llm_transform_2_shortcut: string;
    llm_transform_3_shortcut: string;
    llm_transform_4_shortcut: string;
    voice_mode_toggle_shortcut: string;
    cancel_shortcut: string;
}

export interface VoiceModeSettings {
    wake_word_enabled: boolean;
    wake_word_record: string;
    wake_word_command: string;
    wake_word_cancel: string;
    wake_word_validate: string;
    wake_word_submit: string;
    silence_timeout_ms: number;
}

export interface SmartMicSettings {
    smartmic_enabled: boolean;
    smartmic_port: number;
    smartmic_relay_enabled: boolean;
    smartmic_relay_url: string | null;
    smartmic_machine_id_enabled: boolean;
    smartmic_machine_id: string | null;
    smartmic_token_ttl_hours: number | null;
    smartmic_bind_address: string | null;
}

export interface AppSettings extends SystemSettings, ShortcutSettings, VoiceModeSettings, SmartMicSettings {}
