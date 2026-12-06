use parking_lot::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyEventType {
    Pressed,
    Released,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ShortcutAction {
    StartRecording,
    StartRecordingCommand,
    PasteLastTranscript,
    StartRecordingLlmMode(usize),
    TransformSelectionLlmMode(usize),
    CancelRecording,
    ToggleVoiceMode,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActivationMode {
    PushToTalk,
    ToggleToTalk,
    HoldOrToggle,
}

impl ActivationMode {
    pub fn from_setting(record_mode: &str) -> Self {
        match record_mode {
            "toggle_to_talk" => ActivationMode::ToggleToTalk,
            "hold_or_toggle" => ActivationMode::HoldOrToggle,
            _ => ActivationMode::PushToTalk,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShortcutBinding {
    pub keys: Vec<i32>,
    pub action: ShortcutAction,
    pub activation_mode: ActivationMode,
}

// === Registry ===

#[derive(Debug, Clone)]
pub struct ShortcutRegistry {
    pub bindings: Vec<ShortcutBinding>,
}

// === States ===

pub struct ShortcutState {
    pub suspended: AtomicBool,
    pub is_toggled: AtomicBool,
    pub capture_active: AtomicBool,
    pub capture_available: AtomicBool,
    pub capture_keys: Mutex<Vec<i32>>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum RecordingSource {
    None,
    Standard,
    Llm,
    Command,
}

#[derive(Debug, PartialEq)]
pub(crate) enum HoldOrToggleStep {
    Start,
    StopToggled,
    StopHeld,
    Latch,
    Ignore,
}

pub struct RecordingState {
    pub(crate) source: Mutex<RecordingSource>,
    pub(crate) last_voice_mode_toggle: Mutex<Instant>,
    pub(crate) last_toggle_stop: Mutex<Instant>,
    pub(crate) last_toggle_start: Mutex<Instant>,
    pub(crate) last_press: Mutex<Instant>,
}

impl RecordingState {
    pub fn new() -> Self {
        let past = Instant::now() - Duration::from_secs(1);
        Self {
            source: Mutex::new(RecordingSource::None),
            last_voice_mode_toggle: Mutex::new(past),
            last_toggle_stop: Mutex::new(past),
            last_toggle_start: Mutex::new(past),
            last_press: Mutex::new(past),
        }
    }
}

static RECORDING_STATE: once_cell::sync::Lazy<RecordingState> =
    once_cell::sync::Lazy::new(RecordingState::new);

pub fn recording_state() -> &'static RecordingState {
    &RECORDING_STATE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_map_each_record_mode_when_setting_is_known() {
        let cases = [
            ("push_to_talk", ActivationMode::PushToTalk),
            ("toggle_to_talk", ActivationMode::ToggleToTalk),
            ("hold_or_toggle", ActivationMode::HoldOrToggle),
        ];

        for (setting, expected) in cases {
            assert_eq!(ActivationMode::from_setting(setting), expected);
        }
    }

    #[test]
    fn should_fall_back_to_push_to_talk_when_setting_is_unknown() {
        let mode = ActivationMode::from_setting("hold");

        assert_eq!(mode, ActivationMode::PushToTalk);
    }
}
