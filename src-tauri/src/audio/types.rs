use crate::audio::chunking::ChunkPipeline;
use crate::audio::recorder::AudioRecorder;
use crate::engine::ParakeetEngine;
use cpal::Device;
use parking_lot::Mutex;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize)]
pub struct MicInfo {
    pub id: String,
    pub label: String,
}

#[derive(Default)]
pub struct PreviewSnapshot {
    pub queue: Vec<f32>,
    pub generation: u64,
    pub revision: u64,
}

pub struct AudioState {
    pub recorder: Mutex<Option<AudioRecorder>>,
    pub engine: Mutex<Option<ParakeetEngine>>,
    pub current_file_name: Mutex<Option<String>>,
    recording_mode: AtomicU8,
    recording_trigger: AtomicU8,
    session_trigger: AtomicU8,
    /// Cached audio input device to avoid re-enumerating devices on each recording
    pub cached_device: Mutex<Option<Device>>,
    /// Wake word to strip from the end of the transcription (set by validate trigger)
    pub strip_word: Mutex<Option<String>>,
    pub streaming_handle: Mutex<Option<std::thread::JoinHandle<()>>>,
    pub streaming_stop: Arc<AtomicBool>,
    pub preview_snapshot: Arc<Mutex<PreviewSnapshot>>,
    pub chunk_inference_active: Arc<AtomicBool>,
    /// The chunking pipeline of the active session
    pub chunk_pipeline: Mutex<Option<ChunkPipeline>>,
    session_gen: AtomicU64,
    cancel_gen: AtomicU64,
    /// Spans the whole session, from the record request to the end of
    /// post-processing. Unlike `recorder`, reading it never blocks on the
    /// microphone init and it stays true while the LLM finalizes.
    session_active: AtomicBool,
    submit_key_sent: AtomicBool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RecordingMode {
    Standard = 0,
    Llm = 1,
    Command = 2,
}

impl RecordingMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            RecordingMode::Standard => "standard",
            RecordingMode::Llm => "llm",
            RecordingMode::Command => "command",
        }
    }
}

impl From<u8> for RecordingMode {
    fn from(val: u8) -> Self {
        match val {
            0 => RecordingMode::Standard,
            1 => RecordingMode::Llm,
            2 => RecordingMode::Command,
            _ => RecordingMode::Standard,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitKey {
    Enter,
    CtrlEnter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RecordingTrigger {
    Keyboard = 0,
    WakeWord = 1,
}

impl RecordingTrigger {
    pub const fn as_str(self) -> &'static str {
        match self {
            RecordingTrigger::Keyboard => "keyboard",
            RecordingTrigger::WakeWord => "wake_word",
        }
    }
}

impl From<u8> for RecordingTrigger {
    fn from(val: u8) -> Self {
        match val {
            1 => RecordingTrigger::WakeWord,
            _ => RecordingTrigger::Keyboard,
        }
    }
}

impl AudioState {
    pub fn new() -> Self {
        Self {
            recorder: Mutex::new(None),
            engine: Mutex::new(None),
            current_file_name: Mutex::new(None),
            recording_mode: AtomicU8::new(RecordingMode::Standard as u8),
            recording_trigger: AtomicU8::new(RecordingTrigger::Keyboard as u8),
            session_trigger: AtomicU8::new(RecordingTrigger::Keyboard as u8),
            cached_device: Mutex::new(None),
            strip_word: Mutex::new(None),
            streaming_handle: Mutex::new(None),
            streaming_stop: Arc::new(AtomicBool::new(false)),
            preview_snapshot: Arc::new(Mutex::new(PreviewSnapshot::default())),
            chunk_inference_active: Arc::new(AtomicBool::new(false)),
            chunk_pipeline: Mutex::new(None),
            session_gen: AtomicU64::new(0),
            cancel_gen: AtomicU64::new(0),
            session_active: AtomicBool::new(false),
            submit_key_sent: AtomicBool::new(false),
        }
    }

    pub fn begin_session(&self) -> u64 {
        self.session_gen.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn invalidate_session(&self) {
        self.session_gen.fetch_add(1, Ordering::SeqCst);
    }

    pub fn current_session(&self) -> u64 {
        self.session_gen.load(Ordering::SeqCst)
    }

    pub fn cancel_session(&self) {
        self.cancel_gen.fetch_add(1, Ordering::SeqCst);
    }

    pub fn current_cancel(&self) -> u64 {
        self.cancel_gen.load(Ordering::SeqCst)
    }

    pub fn set_session_active(&self, active: bool) {
        self.session_active.store(active, Ordering::SeqCst);
    }

    pub fn is_session_active(&self) -> bool {
        self.session_active.load(Ordering::SeqCst)
    }

    pub fn set_submit_key_sent(&self, sent: bool) {
        self.submit_key_sent.store(sent, Ordering::SeqCst);
    }

    pub fn is_submit_key_sent(&self) -> bool {
        self.submit_key_sent.load(Ordering::SeqCst)
    }

    pub fn set_recording_mode(&self, mode: RecordingMode) {
        self.recording_mode.store(mode as u8, Ordering::SeqCst);
    }

    pub fn get_recording_mode(&self) -> RecordingMode {
        self.recording_mode.load(Ordering::SeqCst).into()
    }

    pub fn set_recording_trigger(&self, trigger: RecordingTrigger) {
        self.recording_trigger
            .store(trigger as u8, Ordering::SeqCst);
    }

    pub fn get_recording_trigger(&self) -> RecordingTrigger {
        self.recording_trigger.load(Ordering::SeqCst).into()
    }

    pub fn set_session_trigger(&self, trigger: RecordingTrigger) {
        self.session_trigger.store(trigger as u8, Ordering::SeqCst);
    }

    pub fn get_session_trigger(&self) -> RecordingTrigger {
        self.session_trigger.load(Ordering::SeqCst).into()
    }

    /// Sets the cached audio device
    pub fn set_cached_device(&self, device: Option<Device>) {
        *self.cached_device.lock() = device;
    }

    /// Gets a clone of the cached audio device
    pub fn get_cached_device(&self) -> Option<Device> {
        self.cached_device.lock().clone()
    }
}

pub(super) enum RecorderStartError {
    Busy,
    DirUnavailable,
    InitFailed,
    StartFailed,
    Superseded,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begin_session_keeps_the_cancel_counter() {
        let state = AudioState::new();
        let before = state.current_cancel();
        state.begin_session();
        assert_eq!(state.current_cancel(), before);
    }

    #[test]
    fn cancel_session_increments_the_cancel_counter() {
        let state = AudioState::new();
        let before = state.current_cancel();
        state.cancel_session();
        assert_eq!(state.current_cancel(), before + 1);
    }
}
