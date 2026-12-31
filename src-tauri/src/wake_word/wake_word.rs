use crate::audio::helpers::resample;
use crate::audio::types::{AudioState, RecordingMode, RecordingTrigger, SubmitKey};
use crate::audio::vad::{AdaptiveVad, VoiceActivity};
use crate::engine::transcription_engine::TranscriptionEngine;
use crate::shortcuts::types::{recording_state, RecordingSource};
use crate::wake_word::types::{WakeWordAction, WakeWordEntry, WakeWordState};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use log::{debug, error, info, trace, warn};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use strsim::levenshtein;
use tauri::{AppHandle, Emitter, Manager};
use unicode_normalization::UnicodeNormalization;

const SPEECH_START_DELAY_MS: u64 = 120;
const SPEECH_END_DELAY_MS: u64 = 400;
const MAX_SEGMENT_DURATION_S: f32 = 2.0;
/// Tail duration retained in the buffer after a max-duration flush, so a wake
/// word straddling two forced segments can still be matched on the next one.
const MAX_SEGMENT_OVERLAP_MS: u64 = 1000;
/// Must be > SPEECH_START_DELAY_MS to avoid clipping the onset of speech.
const PRE_BUFFER_DURATION_MS: f32 = 400.0;
/// If no audio data is received for this duration, consider the stream dead.
const STREAM_INACTIVITY_TIMEOUT_S: u64 = 10;
const HEARTBEAT_INTERVAL_MS: u64 = 2000;
/// Interval between early partial transcription checks during speech accumulation.
const EARLY_CHECK_INTERVAL_MS: u64 = 300;
/// Minimum buffer duration before the first early partial transcription check.
const EARLY_CHECK_MIN_BUFFER_MS: u64 = 400;
const STANDBY_DELAY_S: u64 = 300;
const RETRY_FIRST_DELAY_MS: u64 = 1000;
const RETRY_DELAY_MS: u64 = 5000;
/// Interval between voice activity detection (VAD) checks.
const VAD_CHECK_INTERVAL_MS: u64 = 33;

static VOICE_MODE_TOGGLE_ACTIVE: AtomicBool = AtomicBool::new(false);

fn retry_delay(failures: u32) -> std::time::Duration {
    std::time::Duration::from_millis(match failures {
        0 | 1 => RETRY_FIRST_DELAY_MS,
        _ => RETRY_DELAY_MS,
    })
}

fn is_standby(idle: std::time::Duration) -> bool {
    idle >= std::time::Duration::from_secs(STANDBY_DELAY_S)
}

/// Number of samples kept as overlap after a max-duration flush. Clamped so the
/// retained tail can never be >= the segment itself, which would stall progress.
fn compute_overlap_samples(overlap_ms: u64, sample_rate: usize, max_samples: usize) -> usize {
    let requested = (overlap_ms as f32 / 1000.0 * sample_rate as f32) as usize;
    let cap = max_samples.saturating_sub(1).min(max_samples / 2);
    requested.min(cap)
}

pub(crate) fn normalize_text(text: &str) -> String {
    text.to_lowercase()
        .nfd()
        // NFD decomposes é into e + \u{0301}; filter out the combining marks
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .map(|w| match w {
            "okay" => "ok",
            "alice" => "alix",
            _ => w,
        })
        .collect::<Vec<&str>>()
        .join(" ")
}

fn matches_wake_word(transcription: &str, wake_word: &str) -> bool {
    let ww_words: Vec<&str> = wake_word.split_whitespace().collect();
    let tr_words: Vec<&str> = transcription.split_whitespace().collect();

    if ww_words.is_empty() {
        return false;
    }

    tr_words.windows(ww_words.len()).any(|window| {
        window
            .iter()
            .zip(&ww_words)
            .all(|(tw, ww)| levenshtein(tw, ww) <= max_distance(ww))
    })
}

fn max_distance(word: &str) -> usize {
    match word.chars().count() {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

pub fn start_listener(app: &AppHandle) {
    let state = app.state::<WakeWordState>();

    let mut thread_handle = state.thread_handle.lock();
    if state.is_active()
        || thread_handle
            .as_ref()
            .is_some_and(|handle| !handle.is_finished())
    {
        debug!("Wake word listener already active");
        return;
    }

    let settings = crate::settings::load_settings(app);

    let mut entries: Vec<WakeWordEntry> = Vec::new();
    if !settings.wake_word_record.trim().is_empty() {
        entries.push(WakeWordEntry {
            word: normalize_text(&settings.wake_word_record),
            action: WakeWordAction::Record(RecordingMode::Standard),
        });
    }
    let llm_settings = crate::llm::helpers::load_llm_connect_settings(app);
    for (index, mode) in llm_settings.modes.iter().enumerate() {
        if !mode.wake_word.trim().is_empty() {
            entries.push(WakeWordEntry {
                word: normalize_text(&mode.wake_word),
                action: WakeWordAction::RecordLlmMode(index),
            });
        }
    }
    if !settings.wake_word_command.trim().is_empty() {
        entries.push(WakeWordEntry {
            word: normalize_text(&settings.wake_word_command),
            action: WakeWordAction::Record(RecordingMode::Command),
        });
    }
    if !settings.wake_word_cancel.trim().is_empty() {
        entries.push(WakeWordEntry {
            word: normalize_text(&settings.wake_word_cancel),
            action: WakeWordAction::Cancel,
        });
    }
    if !settings.wake_word_validate.trim().is_empty() {
        entries.push(WakeWordEntry {
            word: normalize_text(&settings.wake_word_validate),
            action: WakeWordAction::Validate,
        });
    }
    if !settings.wake_word_submit.trim().is_empty() {
        entries.push(WakeWordEntry {
            word: normalize_text(&settings.wake_word_submit),
            action: WakeWordAction::Submit,
        });
    }

    if entries.is_empty() {
        debug!("No wake words configured, listener not started");
        return;
    }

    // Sort by word count descending so longer (more specific) wake words match first
    entries.sort_by(|a, b| {
        b.word
            .split_whitespace()
            .count()
            .cmp(&a.word.split_whitespace().count())
    });

    let stop_signal = state.stop_signal.clone();
    let active = state.active.clone();

    stop_signal.store(false, Ordering::SeqCst);

    let app_handle = app.clone();

    let handle = std::thread::spawn(move || {
        let mut failures: u32 = 0;
        let mut last_use = std::time::Instant::now();
        while !stop_signal.load(Ordering::SeqCst) {
            let result = listener_loop(
                &app_handle,
                &entries,
                &stop_signal,
                &active,
                &mut failures,
                &mut last_use,
            );
            active.store(false, Ordering::SeqCst);
            if stop_signal.load(Ordering::SeqCst) {
                break;
            }
            failures = failures.saturating_add(1);
            if failures == 1 {
                let reason = match result {
                    Ok(()) => "listener ended".to_string(),
                    Err(e) => e.to_string(),
                };
                warn!("Wake word microphone unavailable, retrying: {}", reason);
            }
            std::thread::park_timeout(retry_delay(failures));
        }
        debug!("Wake word listener thread exited");
    });

    *thread_handle = Some(handle);

    let _ = app.emit("wake-word-listening", true);
    info!("Wake word listener started");
}

pub fn stop_listener(app: &AppHandle) {
    let state = app.state::<WakeWordState>();

    let mut thread_handle = state.thread_handle.lock();
    state.stop_signal.store(true, Ordering::SeqCst);
    let Some(handle) = thread_handle.take() else {
        debug!("Wake word listener already inactive");
        return;
    };
    drop(thread_handle);
    handle.thread().unpark();
    let _ = handle.join();

    let _ = app.emit("wake-word-listening", false);
    info!("Wake word listener stopped");
}

pub fn resume_listener(app: &AppHandle) {
    let settings = crate::settings::load_settings(app);
    if settings.wake_word_enabled {
        debug!("Resuming wake word listener");
        start_listener(app);
    }
}

pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = crate::settings::load_settings(app);

    // On first activation, apply French defaults if language is French
    if enabled
        && !s.wake_word_enabled
        && s.language.starts_with("fr")
        && s.wake_word_submit == "thank you alix"
    {
        s.wake_word_submit = "merci alix".to_string();
    }

    s.wake_word_enabled = enabled;
    crate::settings::save_settings(app, &s)?;

    if enabled {
        start_listener(app);
    } else {
        stop_listener(app);
    }

    let _ = app.emit("wake-word-enabled-changed", enabled);

    Ok(())
}

pub fn toggle_voice_mode(app: &AppHandle) {
    if VOICE_MODE_TOGGLE_ACTIVE
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        debug!("Voice mode toggle already in progress, ignoring");
        return;
    }

    let app = app.clone();
    std::thread::spawn(move || {
        let next = !crate::settings::load_settings(&app).wake_word_enabled;
        match set_enabled(&app, next) {
            Ok(()) => {
                let label = if next { "VOICE" } else { "MUTED" };
                crate::overlay::overlay::flash_text_in_overlay(&app, label.to_string());
            }
            Err(e) => error!("Failed to toggle voice mode: {}", e),
        }
        VOICE_MODE_TOGGLE_ACTIVE.store(false, Ordering::SeqCst);
    });
}

/// Try to match the transcription against wake word entries and trigger the
/// corresponding action. Returns `true` if a wake word was matched and acted upon.
fn try_handle_wake_word(
    app: &AppHandle,
    normalized: &str,
    entries: &[WakeWordEntry],
    source: &str,
) -> bool {
    let is_recording = {
        let audio_state = app.state::<AudioState>();
        let recording = audio_state.recorder.lock().is_some();
        recording
    };

    for entry in entries {
        if matches_wake_word(normalized, &entry.word) {
            match entry.action {
                WakeWordAction::Record(mode) if !is_recording => {
                    debug!("Wake word detected ({}) -> mode {:?}", source, mode);
                    if mode == RecordingMode::Command
                        && crate::shortcuts::shortcuts::ensure_command_ready(app, true).is_err()
                    {
                        return true;
                    }
                    let _ = app.emit("wake-word-detected", ());
                    trigger_recording(app, mode);
                    return true;
                }
                WakeWordAction::RecordLlmMode(index) if !is_recording => {
                    debug!("Wake word detected ({}) -> LLM mode {}", source, index);
                    if crate::shortcuts::shortcuts::ensure_llm_mode_ready(app, index, true).is_err()
                    {
                        return true;
                    }
                    let _ = app.emit("wake-word-detected", ());
                    // Silent: back-to-back show_recording_overlay (flash then
                    // record) races webview creation and leaves the final
                    // window invisible on Linux.
                    crate::llm::switch_active_mode_silent(app, index);
                    trigger_recording(app, RecordingMode::Llm);
                    return true;
                }
                WakeWordAction::Cancel
                    if crate::shortcuts::shortcuts::has_cancellable_work(app) =>
                {
                    debug!("Cancel wake word detected ({})", source);
                    let _ = app.emit("wake-word-detected", ());
                    trigger_cancel(app);
                    return true;
                }
                WakeWordAction::Validate if is_recording => {
                    debug!("Validate wake word detected ({})", source);
                    let _ = app.emit("wake-word-detected", ());
                    trigger_validate(app);
                    return true;
                }
                WakeWordAction::Submit if is_recording => {
                    debug!("Submit wake word detected ({})", source);
                    let _ = app.emit("wake-word-detected", ());
                    trigger_submit(app);
                    return true;
                }
                _ => {}
            }
        }
    }
    false
}

fn listener_loop(
    app: &AppHandle,
    entries: &[WakeWordEntry],
    stop_signal: &Arc<std::sync::atomic::AtomicBool>,
    active: &Arc<std::sync::atomic::AtomicBool>,
    failures: &mut u32,
    last_use: &mut std::time::Instant,
) -> anyhow::Result<()> {
    let device = get_device(app, *failures)?;
    let config = device
        .default_input_config()
        .map_err(|e| anyhow::anyhow!("No input config: {}", e))?;

    let sample_rate = config.sample_rate() as usize;
    let channels = config.channels() as usize;

    let (tx, rx) = mpsc::channel::<AudioMessage>();

    let stop = stop_signal.clone();

    let max_samples = (MAX_SEGMENT_DURATION_S * sample_rate as f32) as usize;
    let pre_buffer_capacity = (PRE_BUFFER_DURATION_MS / 1000.0 * sample_rate as f32) as usize;
    let max_overlap_samples =
        compute_overlap_samples(MAX_SEGMENT_OVERLAP_MS, sample_rate, max_samples);

    let stream_error = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let standby = Arc::new(AtomicBool::new(is_standby(last_use.elapsed())));

    let base_config: cpal::StreamConfig = config.clone().into();

    let try_build = |stream_config: &cpal::StreamConfig| -> Result<
        (cpal::Stream, SharedBuffer),
        cpal::BuildStreamError,
    > {
        let sb = new_shared_buffer(max_samples);
        let sb_ret = sb.clone();
        let mut vad_state = VadState::new(
            max_samples,
            pre_buffer_capacity,
            max_overlap_samples,
            sb,
            standby.clone(),
        );
        let tx_clone = tx.clone();
        let stop_clone = stop.clone();
        let se = stream_error.clone();
        let err_fn = move |err| {
            trace!("Wake word stream error: {}", err);
            se.store(true, Ordering::SeqCst);
        };
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                stream_config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    if stop_clone.load(Ordering::SeqCst) {
                        return;
                    }
                    process_audio_callback(data, channels, &mut vad_state, &tx_clone);
                },
                err_fn,
                None,
            )?,
            cpal::SampleFormat::I16 => device.build_input_stream(
                stream_config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    if stop_clone.load(Ordering::SeqCst) {
                        return;
                    }
                    let f32_data: Vec<f32> =
                        data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                    process_audio_callback(&f32_data, channels, &mut vad_state, &tx_clone);
                },
                err_fn,
                None,
            )?,
            f => {
                trace!("Unsupported sample format: {:?}", f);
                return Err(cpal::BuildStreamError::StreamConfigNotSupported);
            }
        };
        Ok((stream, sb_ret))
    };

    let (stream, shared_buffer) =
        crate::audio::helpers::build_input_with_buffer_fallback(&base_config, try_build)?;

    stream
        .play()
        .map_err(|e| anyhow::anyhow!("Failed to start wake word stream: {}", e))?;

    active.store(true, Ordering::SeqCst);
    trace!(
        "Wake word listener loop running (sample_rate={})",
        sample_rate
    );

    let mut last_audio_time = std::time::Instant::now();
    let mut last_early_check = std::time::Instant::now();
    let mut early_check_active = false;
    let min_early_samples =
        (EARLY_CHECK_MIN_BUFFER_MS as f32 / 1000.0 * sample_rate as f32) as usize;

    loop {
        if stop_signal.load(Ordering::SeqCst) {
            break;
        }

        if app.state::<AudioState>().is_session_active() {
            *last_use = std::time::Instant::now();
        }
        let in_standby = is_standby(last_use.elapsed());
        if standby.swap(in_standby, Ordering::SeqCst) != in_standby {
            debug!("Wake word listener standby: {}", in_standby);
        }

        // Use a shorter timeout to allow periodic early checks
        match rx.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(AudioMessage::Segment(segment)) => {
                last_audio_time = std::time::Instant::now();
                mark_microphone_restored(failures);
                // A completed segment arrived (silence cutoff or max duration).
                // Reset early check state since the segment is done.
                early_check_active = false;

                if stop_signal.load(Ordering::SeqCst) {
                    break;
                }

                if let Some((text, normalized)) =
                    resample_and_transcribe(app, &segment, sample_rate)
                {
                    trace!(
                        "Wake word segment transcription: \"{}\" (normalized: \"{}\")",
                        text,
                        normalized
                    );
                    try_handle_wake_word(app, &normalized, entries, "segment");
                }
            }
            Ok(AudioMessage::Heartbeat) => {
                last_audio_time = std::time::Instant::now();
                mark_microphone_restored(failures);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if stream_error.load(Ordering::SeqCst) {
                    return Err(anyhow::anyhow!("Wake word stream error"));
                }
                if last_audio_time.elapsed()
                    >= std::time::Duration::from_secs(STREAM_INACTIVITY_TIMEOUT_S)
                {
                    return Err(anyhow::anyhow!(
                        "No audio data received for {}s",
                        STREAM_INACTIVITY_TIMEOUT_S
                    ));
                }

                // Early partial transcription check: snapshot the in-progress
                // buffer and transcribe it to detect the wake word sooner.
                let snapshot = {
                    if in_standby {
                        None
                    } else if let Ok(shared) = shared_buffer.try_lock() {
                        if shared.speech_active && shared.buffer.len() >= min_early_samples {
                            Some(shared.buffer.clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                };

                if let Some(partial_buf) = snapshot {
                    if !early_check_active {
                        // First time we see enough buffer: start the early check timer
                        early_check_active = true;
                        last_early_check = std::time::Instant::now()
                            - std::time::Duration::from_millis(EARLY_CHECK_INTERVAL_MS);
                    }

                    if last_early_check.elapsed()
                        >= std::time::Duration::from_millis(EARLY_CHECK_INTERVAL_MS)
                    {
                        last_early_check = std::time::Instant::now();

                        if let Some((text, normalized)) =
                            resample_and_transcribe(app, &partial_buf, sample_rate)
                        {
                            trace!(
                                "Wake word early check: \"{}\" (normalized: \"{}\")",
                                text,
                                normalized
                            );
                            if try_handle_wake_word(app, &normalized, entries, "early") {
                                // Wake word detected early, drain pending
                                // segments to avoid duplicate triggers
                                while rx.try_recv().is_ok() {}
                                early_check_active = false;
                            }
                        }
                    }
                } else {
                    early_check_active = false;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    drop(stream);
    Ok(())
}

fn mark_microphone_restored(failures: &mut u32) {
    if *failures > 0 {
        info!("Wake word microphone restored");
        *failures = 0;
    }
}

/// Shared buffer state between the audio callback thread and the listener loop,
/// allowing the listener to periodically snapshot the in-progress buffer for
/// early partial transcription without waiting for silence or max duration.
struct SharedBufferInner {
    buffer: Vec<f32>,
    speech_active: bool,
}

type SharedBuffer = Arc<Mutex<SharedBufferInner>>;

fn new_shared_buffer(capacity: usize) -> SharedBuffer {
    Arc::new(Mutex::new(SharedBufferInner {
        buffer: Vec::with_capacity(capacity),
        speech_active: false,
    }))
}

struct VadState {
    buffer: Vec<f32>,
    max_samples: usize,
    max_overlap_samples: usize,
    pre_buffer: VecDeque<f32>,
    pre_buffer_capacity: usize,
    speech_active: bool,
    speech_start_time: Option<std::time::Instant>,
    silence_start_time: Option<std::time::Instant>,
    acc_sum_squares: f32,
    acc_count: usize,
    vad: AdaptiveVad,
    last_check: std::time::Instant,
    last_heartbeat: std::time::Instant,
    shared_buffer: SharedBuffer,
    standby: Arc<AtomicBool>,
}

impl VadState {
    fn new(
        max_samples: usize,
        pre_buffer_capacity: usize,
        max_overlap_samples: usize,
        shared_buffer: SharedBuffer,
        standby: Arc<AtomicBool>,
    ) -> Self {
        Self {
            buffer: Vec::with_capacity(max_samples),
            max_samples,
            max_overlap_samples,
            pre_buffer: VecDeque::with_capacity(pre_buffer_capacity),
            pre_buffer_capacity,
            speech_active: false,
            speech_start_time: None,
            silence_start_time: None,
            acc_sum_squares: 0.0,
            acc_count: 0,
            vad: AdaptiveVad::new(),
            last_check: std::time::Instant::now(),
            last_heartbeat: std::time::Instant::now(),
            shared_buffer,
            standby,
        }
    }

    /// Synchronize the local buffer state to the shared buffer so the listener
    /// loop can snapshot it for partial transcription.
    fn sync_shared_buffer(&self) {
        if let Ok(mut shared) = self.shared_buffer.try_lock() {
            shared.speech_active = self.speech_active;
            if self.speech_active {
                shared.buffer.clear();
                shared.buffer.extend_from_slice(&self.buffer);
            } else {
                shared.buffer.clear();
            }
        }
    }
}

/// This enum acts as a watchdog mechanism: the `Heartbeat` variant keeps the
/// `listener_loop` alive during long periods of silence, preventing inaccurate
/// stream destructions.
#[derive(Debug)]
enum AudioMessage {
    Segment(Vec<f32>),
    Heartbeat,
}

fn process_audio_callback(
    data: &[f32],
    channels: usize,
    state: &mut VadState,
    tx: &mpsc::Sender<AudioMessage>,
) {
    for frame in data.chunks_exact(channels) {
        let sample = if channels == 1 {
            frame[0]
        } else {
            frame.iter().sum::<f32>() / channels as f32
        };

        state.acc_sum_squares += sample * sample;
        state.acc_count += 1;

        if state.speech_active {
            if state.buffer.len() < state.max_samples {
                state.buffer.push(sample);
            }
        } else {
            if state.pre_buffer.len() >= state.pre_buffer_capacity {
                state.pre_buffer.pop_front();
            }
            state.pre_buffer.push_back(sample);
        }
    }

    if state.last_check.elapsed() < std::time::Duration::from_millis(VAD_CHECK_INTERVAL_MS) {
        return;
    }
    state.last_check = std::time::Instant::now();

    if state.acc_count == 0 {
        return;
    }

    let rms = (state.acc_sum_squares / state.acc_count as f32).sqrt();
    state.acc_sum_squares = 0.0;
    state.acc_count = 0;

    let activity = state.vad.update(rms);

    if !state.speech_active {
        if state.last_heartbeat.elapsed() >= std::time::Duration::from_millis(HEARTBEAT_INTERVAL_MS)
        {
            state.last_heartbeat = std::time::Instant::now();
            let _ = tx.send(AudioMessage::Heartbeat);
        }

        match activity {
            VoiceActivity::Active => match state.speech_start_time {
                Some(start) => {
                    if start.elapsed() >= std::time::Duration::from_millis(SPEECH_START_DELAY_MS) {
                        state.speech_active = true;
                        state.silence_start_time = None;

                        state.buffer.clear();
                        state.buffer.extend(state.pre_buffer.drain(..));
                        state.sync_shared_buffer();
                        trace!(
                            "Wake word VAD: speech started (pre-buffer: {} samples)",
                            state.buffer.len()
                        );
                    }
                }
                None => {
                    state.speech_start_time = Some(std::time::Instant::now());
                }
            },
            VoiceActivity::NotStarted => state.speech_start_time = None,
            VoiceActivity::Silent => {
                state.speech_start_time = None;
                state.vad.reset_speech_state();
            }
        }
    } else {
        // Sync the shared buffer so the listener loop can snapshot it
        state.sync_shared_buffer();

        if rms < state.vad.silence_threshold() {
            match state.silence_start_time {
                Some(start) => {
                    if start.elapsed() >= std::time::Duration::from_millis(SPEECH_END_DELAY_MS) {
                        let segment = std::mem::take(&mut state.buffer);
                        state.speech_active = false;
                        state.silence_start_time = None;
                        state.speech_start_time = None;
                        state.vad.reset_speech_state();
                        state.sync_shared_buffer();

                        if !segment.is_empty() {
                            let _ = tx.send(AudioMessage::Segment(segment));
                        }
                    }
                }
                None => {
                    state.silence_start_time = Some(std::time::Instant::now());
                }
            }
        } else {
            state.silence_start_time = None;
        }

        if state.buffer.len() >= state.max_samples {
            let overlap = state.max_overlap_samples.min(state.buffer.len());
            let split_at = state.buffer.len() - overlap;
            let segment = if state.standby.load(Ordering::SeqCst) {
                state.buffer.clone()
            } else {
                state.buffer[..split_at].to_vec()
            };
            state.buffer.drain(..split_at);
            // Keep tail as overlap to avoid splitting wake words across segments
            state.sync_shared_buffer();

            if !segment.is_empty() {
                let _ = tx.send(AudioMessage::Segment(segment));
            }
        }
    }
}

/// Resample audio to 16 kHz if needed and transcribe it. Returns `(text, normalized)`
/// or `None` if the buffer is too short.
fn resample_and_transcribe(
    app: &AppHandle,
    samples: &[f32],
    sample_rate: usize,
) -> Option<(String, String)> {
    let samples_16k = if sample_rate != 16000 {
        resample(samples, sample_rate, 16000)
    } else {
        samples.to_vec()
    };

    if samples_16k.len() < 1600 {
        return None;
    }

    match transcribe_segment(app, samples_16k) {
        Ok(text) => {
            let normalized = normalize_text(&text);
            Some((text, normalized))
        }
        Err(e) => {
            warn!("Wake word transcription failed: {}", e);
            None
        }
    }
}

fn transcribe_segment(app: &AppHandle, samples: Vec<f32>) -> anyhow::Result<String> {
    let audio_state = app.state::<AudioState>();

    {
        let mut engine_guard = audio_state.engine.lock();
        if engine_guard.is_none() {
            let model = app.state::<Arc<crate::model::Model>>();
            let model_path = model
                .get_model_path()
                .map_err(|e| anyhow::anyhow!("Failed to get model path: {}", e))?;

            let new_engine =
                crate::engine::ParakeetEngine::load_int8(&model_path, model.get_tokenizer_path())
                    .map_err(|e| anyhow::anyhow!("Failed to load model: {}", e))?;

            *engine_guard = Some(new_engine);
            debug!("Model loaded for wake word detection");
        }
    }

    let mut engine_guard = audio_state.engine.lock();
    let engine = engine_guard
        .as_mut()
        .ok_or_else(|| anyhow::anyhow!("Engine not loaded"))?;

    // The engine is shared with dictation; resync so the boost tree reflects
    // the current dictionary instead of whatever the last dictation armed.
    crate::dictionary::sync_boost_words(
        engine,
        &app.state::<crate::dictionary::Dictionary>().get(),
    );

    let result = engine
        .transcribe_samples(samples, None)
        .map_err(|e| anyhow::anyhow!("Transcription failed: {}", e))?;

    Ok(result.text)
}

fn trigger_recording(app: &AppHandle, mode: RecordingMode) {
    let audio_state = app.state::<AudioState>();
    audio_state.set_recording_trigger(RecordingTrigger::WakeWord);

    crate::onboarding::onboarding::capture_focus_at_record_start(app);
    crate::audio::record_audio(app, mode);

    let source = match mode {
        RecordingMode::Standard => RecordingSource::Standard,
        RecordingMode::Llm => RecordingSource::Llm,
        RecordingMode::Command => RecordingSource::Command,
    };
    let mut src = recording_state().source.lock();
    *src = source;

    debug!("Recording triggered by wake word (mode: {:?})", mode);
}

fn trigger_validate(app: &AppHandle) {
    let audio_state = app.state::<AudioState>();
    audio_state.set_recording_trigger(RecordingTrigger::Keyboard);

    // Set the wake word to strip from the transcription
    let settings = crate::settings::load_settings(app);
    *audio_state.strip_word.lock() = Some(settings.wake_word_validate);

    let mut source = recording_state().source.lock();
    *source = RecordingSource::None;
    drop(source);

    // Stop recording normally (transcribes + pastes, stripping the wake word)
    // Validate does NOT press Enter
    crate::audio::stop_recording(app);
}

fn trigger_submit(app: &AppHandle) {
    let audio_state = app.state::<AudioState>();
    audio_state.set_recording_trigger(RecordingTrigger::Keyboard);

    // Set the wake word to strip from the transcription
    let settings = crate::settings::load_settings(app);
    *audio_state.strip_word.lock() = Some(settings.wake_word_submit);

    let mut source = recording_state().source.lock();
    *source = RecordingSource::None;
    drop(source);

    // Stop recording normally (transcribes + pastes, stripping the wake word)
    // Wait for transcription to complete before sending Enter
    let path = crate::audio::stop_recording(app);

    // Submit presses Enter only after transcription succeeded
    match (path.is_some(), audio_state.is_submit_key_sent()) {
        (true, false) => match crate::audio::simulate_submit_key(app, SubmitKey::Enter) {
            Ok(()) => debug!("Submit wake word auto-enter handler completed"),
            Err(e) => error!("Failed to simulate Enter key: {}", e),
        },
        (true, true) => debug!("Submit wake word: auto submit already sent the key"),
        (false, _) => debug!("Submit wake word: no transcription produced, skipping Enter"),
    }
}

fn trigger_cancel(app: &AppHandle) {
    crate::shortcuts::shortcuts::force_cancel_recording(app);
    debug!("Recording cancelled by cancel wake word");
}

fn get_device(app: &AppHandle, failures: u32) -> anyhow::Result<cpal::Device> {
    let audio_state = app.state::<AudioState>();

    #[cfg(not(target_os = "linux"))]
    if failures > 0 {
        if let Some(mic_id) = crate::settings::load_settings(app).mic_id {
            let device = crate::audio::microphone::resolve_device_for_recording(&mic_id)?.0;
            audio_state.set_cached_device(Some(device.clone()));
            return Ok(device);
        }
    }
    #[cfg(target_os = "linux")]
    let _ = failures;

    if let Some(device) = audio_state.get_cached_device() {
        return Ok(device);
    }

    let host = cpal::default_host();
    host.default_input_device()
        .ok_or_else(|| anyhow::anyhow!("No default input device available"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SAMPLE_RATE: usize = 16_000;

    fn test_vad_state() -> VadState {
        let max_samples = TEST_SAMPLE_RATE * 2;
        VadState::new(
            max_samples,
            TEST_SAMPLE_RATE * 400 / 1000,
            TEST_SAMPLE_RATE,
            new_shared_buffer(max_samples),
            Arc::new(AtomicBool::new(false)),
        )
    }

    fn flush_at_max_duration(standby: bool) -> (Vec<f32>, Vec<f32>) {
        let (tx, rx) = mpsc::channel::<AudioMessage>();
        let mut state = test_vad_state();
        state.standby.store(standby, Ordering::SeqCst);
        calibrate_vad(&mut state, 0.0015);
        start_weak_speech(&mut state, &tx);
        state.buffer = (0..state.max_samples).map(|i| i as f32).collect();
        process_vad_tick(&mut state, 0.013, &tx);
        (receive_next_segment(&rx), state.buffer)
    }

    #[test]
    fn standby_flush_sends_the_whole_buffer_and_keeps_the_overlap() {
        let (segment, kept) = flush_at_max_duration(true);
        assert_eq!(segment.len(), TEST_SAMPLE_RATE * 2);
        assert_eq!(kept.len(), TEST_SAMPLE_RATE);
        assert_eq!(segment[TEST_SAMPLE_RATE..], kept[..]);
    }

    #[test]
    fn normal_flush_sends_only_the_audio_before_the_overlap() {
        let (segment, kept) = flush_at_max_duration(false);
        assert_eq!(segment.len(), TEST_SAMPLE_RATE);
        assert_eq!(kept.len(), TEST_SAMPLE_RATE);
        assert_eq!(segment[TEST_SAMPLE_RATE - 1] + 1.0, kept[0]);
    }

    #[test]
    fn standby_starts_after_the_idle_delay() {
        let delay = std::time::Duration::from_secs(STANDBY_DELAY_S);
        assert!(!is_standby(delay - std::time::Duration::from_millis(1)));
        assert!(is_standby(delay));
    }

    fn process_vad_tick(state: &mut VadState, rms: f32, tx: &mpsc::Sender<AudioMessage>) {
        state.last_check = std::time::Instant::now() - std::time::Duration::from_millis(34);
        let samples = vec![rms; TEST_SAMPLE_RATE * VAD_CHECK_INTERVAL_MS as usize / 1000];
        process_audio_callback(&samples, 1, state, tx);
    }

    fn calibrate_vad(state: &mut VadState, rms: f32) {
        for _ in 0..1000 / VAD_CHECK_INTERVAL_MS * 2 {
            state.vad.observe(rms);
        }
    }

    fn start_weak_speech(state: &mut VadState, tx: &mpsc::Sender<AudioMessage>) {
        for _ in 0..3 {
            process_vad_tick(state, 0.013, tx);
        }
        assert!(state.speech_start_time.is_some());
        state.speech_start_time =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(121));
        process_vad_tick(state, 0.004, tx);
        assert!(state.speech_active);
    }

    fn receive_next_segment(rx: &mpsc::Receiver<AudioMessage>) -> Vec<f32> {
        loop {
            match rx.try_recv().expect("completed segment should be sent") {
                AudioMessage::Segment(seg) => return seg,
                AudioMessage::Heartbeat => continue,
            }
        }
    }

    #[test]
    fn weak_variable_speech_uses_vad_hysteresis_during_start_delay() {
        let (tx, _rx) = mpsc::channel::<AudioMessage>();
        let mut state = test_vad_state();
        calibrate_vad(&mut state, 0.0015);

        start_weak_speech(&mut state, &tx);

        assert!(!state.buffer.is_empty());
    }

    #[test]
    fn silent_candidate_resets_and_rearms_on_new_speech() {
        let (tx, _rx) = mpsc::channel::<AudioMessage>();
        let mut state = test_vad_state();
        calibrate_vad(&mut state, 0.0015);
        for _ in 0..3 {
            process_vad_tick(&mut state, 0.013, &tx);
        }
        assert!(state.speech_start_time.is_some());

        for _ in 0..10 {
            process_vad_tick(&mut state, 0.0, &tx);
        }
        assert!(!state.speech_active);
        assert!(state.speech_start_time.is_none());

        for _ in 0..10 {
            process_vad_tick(&mut state, 0.003, &tx);
        }
        assert!(state.speech_start_time.is_none());

        for _ in 0..3 {
            process_vad_tick(&mut state, 0.013, &tx);
        }
        assert!(state.speech_start_time.is_some());
    }

    #[test]
    fn completed_segment_resets_vad_for_next_candidate() {
        let (tx, rx) = mpsc::channel::<AudioMessage>();
        let mut state = test_vad_state();
        calibrate_vad(&mut state, 0.0015);
        start_weak_speech(&mut state, &tx);

        process_vad_tick(&mut state, 0.0, &tx);
        state.silence_start_time =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(401));
        process_vad_tick(&mut state, 0.0, &tx);

        assert!(!state.speech_active);
        assert!(state.speech_start_time.is_none());
        assert!(!receive_next_segment(&rx).is_empty());

        for _ in 0..10 {
            process_vad_tick(&mut state, 0.0045, &tx);
        }
        assert!(state.speech_start_time.is_none());

        for _ in 0..3 {
            process_vad_tick(&mut state, 0.013, &tx);
        }
        assert!(state.speech_start_time.is_some());
    }

    #[test]
    fn silence_sends_heartbeat_before_the_inactivity_timeout() {
        let (tx, rx) = mpsc::channel::<AudioMessage>();
        let mut state = test_vad_state();
        calibrate_vad(&mut state, 0.0015);

        process_vad_tick(&mut state, 0.0, &tx);
        assert!(rx.try_recv().is_err());

        state.last_heartbeat =
            std::time::Instant::now() - std::time::Duration::from_millis(HEARTBEAT_INTERVAL_MS);
        process_vad_tick(&mut state, 0.0, &tx);

        assert!(matches!(rx.try_recv(), Ok(AudioMessage::Heartbeat)));
    }

    #[test]
    fn test_compute_overlap_samples_nominal() {
        // 1000ms @ 16kHz = 16000, well below max_samples (2s = 32000)
        assert_eq!(compute_overlap_samples(1000, 16000, 32000), 16000);
    }

    #[test]
    fn test_compute_overlap_samples_capped_to_half() {
        // Overlap request larger than half of max_samples must be capped
        // so we always make forward progress on the flushed segment.
        assert_eq!(compute_overlap_samples(3000, 16000, 32000), 16000);
    }

    #[test]
    fn test_compute_overlap_samples_zero() {
        assert_eq!(compute_overlap_samples(0, 16000, 32000), 0);
    }

    #[test]
    fn test_compute_overlap_samples_tiny_buffer() {
        // If max_samples is tiny, we still reserve at least 1 sample of flush.
        assert_eq!(compute_overlap_samples(1000, 16000, 2), 1);
    }

    #[test]
    fn test_retry_delay_first_attempt_is_short() {
        assert_eq!(retry_delay(1), std::time::Duration::from_millis(1000));
    }

    #[test]
    fn test_retry_delay_then_steady() {
        assert_eq!(retry_delay(2), std::time::Duration::from_millis(5000));
        assert_eq!(
            retry_delay(u32::MAX),
            std::time::Duration::from_millis(5000)
        );
    }

    #[test]
    fn test_mark_microphone_restored_resets_failures() {
        let mut failures = 3;
        mark_microphone_restored(&mut failures);
        assert_eq!(failures, 0);
    }

    #[test]
    fn test_normalize_text_lowercase() {
        assert_eq!(normalize_text("MURMURE"), "murmure");
    }

    #[test]
    fn test_normalize_text_accents() {
        assert_eq!(normalize_text("murmùre"), "murmure");
        assert_eq!(normalize_text("écoute"), "ecoute");
        assert_eq!(normalize_text("café"), "cafe");
    }

    #[test]
    fn test_normalize_text_punctuation() {
        assert_eq!(normalize_text("murmure!"), "murmure");
        assert_eq!(normalize_text("murmure."), "murmure");
        assert_eq!(normalize_text("\"murmure\""), "murmure");
    }

    #[test]
    fn test_normalize_text_whitespace() {
        assert_eq!(normalize_text("  murmure  "), "murmure");
        assert_eq!(normalize_text("bonjour   murmure"), "bonjour murmure");
    }

    #[test]
    fn test_normalize_text_combined() {
        assert_eq!(normalize_text("  Écoute, MURMÙRE!  "), "ecoute murmure");
    }

    #[test]
    fn test_matches_wake_word_rejects_substring_inside_word() {
        assert!(!matches_wake_word("book", "ok"));
        assert!(!matches_wake_word("token", "ok"));
        assert!(!matches_wake_word("book alix", "ok alix"));
    }

    #[test]
    fn test_matches_wake_word_exact_word() {
        assert!(matches_wake_word("murmure", "murmure"));
    }

    #[test]
    fn test_matches_wake_word_levenshtein_one_char() {
        // 1 edit distance: "murmur" vs "murmure" (missing 'e')
        assert!(matches_wake_word("murmur", "murmure"));
        // 1 edit distance: "murmurre" vs "murmure" (extra 'r')
        assert!(matches_wake_word("murmurre", "murmure"));
        // 1 edit distance: "nurmure" vs "murmure" (substitution)
        assert!(matches_wake_word("nurmure", "murmure"));
    }

    #[test]
    fn test_matches_wake_word_levenshtein_two_chars() {
        assert!(!matches_wake_word("mirmur", "murmure"));
        assert!(matches_wake_word("asistan", "assistant"));
    }

    #[test]
    fn test_matches_wake_word_too_distant() {
        // 3+ edit distance: should NOT match
        assert!(!matches_wake_word("miracle", "murmure"));
        assert!(!matches_wake_word("asista", "assistant"));
    }

    #[test]
    fn test_matches_wake_word_short_word() {
        assert!(matches_wake_word("helo", "hello"));
        assert!(matches_wake_word("alex", "alix"));
        assert!(!matches_wake_word("lit", "alix"));
        assert!(!matches_wake_word("dix", "alix"));
        assert!(!matches_wake_word("six", "alix"));
        assert!(matches_wake_word("ok", "ok"));
        assert!(!matches_wake_word("ot", "ok"));
        assert!(!matches_wake_word("ab", "ok"));
    }

    #[test]
    fn test_matches_wake_word_in_sentence() {
        assert!(matches_wake_word(
            "bonjour nurmure comment ca va",
            "murmure"
        ));
    }

    #[test]
    fn test_matches_wake_word_no_match() {
        assert!(!matches_wake_word("bonjour comment ca va", "murmure"));
    }

    #[test]
    fn test_matches_multi_word_exact() {
        assert!(matches_wake_word("ok murmure", "ok murmure"));
    }

    #[test]
    fn test_matches_multi_word_in_sentence() {
        assert!(matches_wake_word("bonjour ok murmure merci", "ok murmure"));
    }

    #[test]
    fn test_matches_multi_word_fuzzy() {
        assert!(matches_wake_word("ok murmur", "ok murmure"));
        assert!(!matches_wake_word("oc murmur", "ok murmure"));
    }

    #[test]
    fn test_matches_ok_alix_fuzzy() {
        assert!(matches_wake_word("bonjour ok alex merci", "ok alix"));
        assert!(matches_wake_word("ok alis", "ok alix"));
    }

    #[test]
    fn test_matches_ok_alix_rejects_short_word_neighbours() {
        assert!(!matches_wake_word("on alix", "ok alix"));
        assert!(!matches_wake_word("ou alix", "ok alix"));
        assert!(!matches_wake_word("oh alix", "ok alix"));
        assert!(!matches_wake_word("ok lit", "ok alix"));
        assert!(!matches_wake_word("ok six", "ok alix"));
    }

    #[test]
    fn test_matches_multi_word_no_match() {
        assert!(!matches_wake_word("bonjour murmure", "ok murmure"));
    }

    #[test]
    fn test_matches_multi_word_too_short() {
        assert!(!matches_wake_word("ok", "ok murmure"));
    }

    #[test]
    fn test_normalize_text_okay_to_ok() {
        assert_eq!(normalize_text("okay"), "ok");
        assert_eq!(normalize_text("Okay Alix"), "ok alix");
        assert_eq!(normalize_text("okay alix"), "ok alix");
    }

    #[test]
    fn test_normalize_text_alice_to_alix() {
        assert_eq!(normalize_text("alice"), "alix");
        assert_eq!(normalize_text("Alice"), "alix");
        assert_eq!(normalize_text("Ok Alice"), "ok alix");
        assert_eq!(normalize_text("Okay Alice"), "ok alix");
        assert_eq!(normalize_text("alice command"), "alix command");
        assert_eq!(normalize_text("merci Alix"), "merci alix");
        assert_eq!(normalize_text("merci Alice"), "merci alix");
    }

    #[test]
    fn test_matches_okay_alix_wake_word() {
        let normalized = normalize_text("Okay Alix");
        assert!(matches_wake_word(&normalized, "ok alix"));
    }

    #[test]
    fn test_matches_alice_wake_word() {
        let normalized = normalize_text("Ok Alice");
        assert!(matches_wake_word(&normalized, "ok alix"));

        let normalized = normalize_text("Alice command");
        assert!(matches_wake_word(&normalized, "alix command"));

        let normalized = normalize_text("Alice cancel");
        assert!(matches_wake_word(&normalized, "alix cancel"));

        let normalized = normalize_text("merci Alix");
        assert!(matches_wake_word(&normalized, "merci alix"));

        let normalized = normalize_text("merci Alice");
        assert!(matches_wake_word(&normalized, "merci alix"));

        let normalized = normalize_text("OK, Alice.");
        assert!(matches_wake_word(&normalized, "ok alix"));

        let normalized = normalize_text("Okay, Alice.");
        assert!(matches_wake_word(&normalized, "ok alix"));
    }
}
