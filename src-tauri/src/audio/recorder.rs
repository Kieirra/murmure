use crate::audio::chunking::{ChunkJob, Chunker, PreviewLink};
use crate::audio::helpers::{create_wav_writer, CAPTURE_BUFFER_FRAMES};
use crate::audio::output_volume::LoweredState;
use crate::audio::sound;
use crate::audio::types::RecordingTrigger;
use crate::audio::vad::{AdaptiveVad, VoiceActivity};
use anyhow::{Context, Error, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::Device;
use hound::WavWriter;
use log::{debug, error, trace};
use parking_lot::Mutex;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};

type WavWriterType = WavWriter<BufWriter<File>>;
type SharedWriter = Arc<Mutex<Option<WavWriterType>>>;

const DIGITAL_SILENCE_MIN_SECS: usize = 2;

// The audible part of start_record.mp3 ends at 190 ms. Capture starts after it so the
// beep is neither picked up by the microphone nor lowered by the output ducking. The
// output warmup sent before the microphone opened delays the beep only by its remainder.
const START_BEEP_AUDIBLE_DURATION: std::time::Duration = std::time::Duration::from_millis(190);

fn start_beep_wait(since_prewarm: std::time::Duration) -> std::time::Duration {
    START_BEEP_AUDIBLE_DURATION + sound::STREAM_WARMUP_DURATION.saturating_sub(since_prewarm)
}

const STOP_POST_ROLL_MIN: std::time::Duration = std::time::Duration::from_millis(200);
const STOP_POST_ROLL_MAX: std::time::Duration = std::time::Duration::from_millis(300);

fn stop_post_roll(sample_rate: u32) -> std::time::Duration {
    std::time::Duration::from_secs(u64::from(CAPTURE_BUFFER_FRAMES))
        .checked_div(sample_rate)
        .unwrap_or(STOP_POST_ROLL_MAX)
        .clamp(STOP_POST_ROLL_MIN, STOP_POST_ROLL_MAX)
}

// Wrapper to safely store Stream. Stream on macOS doesn't implement Send.
pub struct SendStream(pub Option<cpal::Stream>);
unsafe impl Send for SendStream {}
unsafe impl Sync for SendStream {}

pub struct AudioRecorder {
    writer: SharedWriter,
    stream: SendStream,
    writer_thread: Option<JoinHandle<bool>>,
    digital_silence: bool,
    app_handle: AppHandle,
    start_time: Option<std::time::Instant>,
    previous_default_source: Option<String>,
    lowered_output: Option<LoweredState>,
    sample_rate: u32,
}

impl AudioRecorder {
    pub fn new(app: AppHandle, file_path: &Path) -> Result<Self> {
        let audio_state = app.state::<crate::audio::types::AudioState>();
        let recording_trigger = audio_state.get_recording_trigger();
        let chunk_cfg = audio_state
            .chunk_pipeline
            .lock()
            .as_ref()
            .map(|pipeline| pipeline.sender());

        let (device, previous_default_source) = Self::get_device(app.clone())?;
        let config = match device
            .default_input_config()
            .context("No input config available")
        {
            Ok(config) => config,
            Err(error) => {
                crate::audio::microphone::restore_default_source_after_recording(
                    previous_default_source,
                );
                return Err(error);
            }
        };

        let writer = match create_wav_writer(file_path, &config) {
            Ok(writer) => writer,
            Err(error) => {
                crate::audio::microphone::restore_default_source_after_recording(
                    previous_default_source,
                );
                return Err(error);
            }
        };
        let writer_arc = Arc::new(Mutex::new(Some(writer)));

        let preview_link = PreviewLink::from_state(
            &audio_state,
            crate::settings::load_settings(&app).streaming_preview,
        );

        let writer_ctx = WriterThreadCtx {
            app: app.clone(),
            recording_trigger,
            chunk_cfg,
            preview_link,
            sample_rate: config.sample_rate(),
        };

        let (stream, writer_thread) =
            match build_stream(&device, &config, writer_arc.clone(), writer_ctx) {
                Ok(parts) => parts,
                Err(error) => {
                    crate::audio::microphone::restore_default_source_after_recording(
                        previous_default_source,
                    );
                    return Err(error);
                }
            };

        Ok(Self {
            writer: writer_arc,
            stream: SendStream(Some(stream)),
            writer_thread: Some(writer_thread),
            digital_silence: false,
            app_handle: app,
            start_time: None,
            previous_default_source,
            lowered_output: None,
            sample_rate: config.sample_rate(),
        })
    }

    fn get_device(app: AppHandle) -> Result<(Device, Option<String>), Error> {
        let settings = crate::settings::load_settings(&app);

        if let Some(ref mic_id) = settings.mic_id {
            debug!("Resolving the manually selected microphone");
            return crate::audio::microphone::resolve_device_for_recording(mic_id);
        }

        // Automatic mode: use system default
        let host = cpal::default_host();
        let default_device = host
            .default_input_device()
            .context("No default input device available")?;
        debug!("Selected microphone: system default");
        Ok((default_device, None))
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn digital_silence(&self) -> bool {
        self.digital_silence
    }

    pub fn stop_post_roll(&self) -> std::time::Duration {
        stop_post_roll(self.sample_rate)
    }

    pub fn start(
        &mut self,
        play_sound: bool,
        prewarm_at: std::time::Instant,
    ) -> Result<std::time::Duration> {
        let mut beep_wait = std::time::Duration::ZERO;
        if let Some(stream) = &self.stream.0 {
            let settings = crate::settings::load_settings(&self.app_handle);
            if play_sound {
                sound::play_sound(&self.app_handle, sound::Sound::StartRecording);
                if settings.sound_enabled {
                    beep_wait = start_beep_wait(prewarm_at.elapsed());
                    std::thread::sleep(beep_wait);
                }
            }
            stream.play().context("Failed to start stream")?;
            self.start_time = Some(std::time::Instant::now());
            if settings.lower_output_while_recording {
                self.lowered_output = crate::audio::output_volume::lower_and_persist(
                    &self.app_handle,
                    settings.output_volume_while_recording,
                );
            }
        }
        Ok(beep_wait)
    }

    fn restore_output_volume(&mut self) {
        if let Some(state) = self.lowered_output.take() {
            crate::audio::output_volume::restore_and_save_pending(&self.app_handle, &state);
        }
    }

    pub fn close_input(&mut self) {
        self.stream.0 = None;
        self.start_time = None;
    }

    pub fn stop(&mut self, play_sound: bool) -> Result<()> {
        // Drop stream first to stop recording. This also drops the sample
        // sender, which lets the writer thread drain pending samples and exit.
        self.close_input();

        if let Some(handle) = self.writer_thread.take() {
            let drain_start = std::time::Instant::now();
            self.digital_silence = handle.join().unwrap_or(false);
            debug!("Writer thread drained in {:?}", drain_start.elapsed());
        }

        // Finalize writer
        let mut result = Ok(());
        let mut writer_guard = self.writer.lock();
        if let Some(writer) = writer_guard.take() {
            result = writer.finalize().context("Failed to finalize WAV file");
            if result.is_ok() && play_sound {
                sound::play_sound(&self.app_handle, sound::Sound::StopRecording);
            }
        }
        drop(writer_guard);

        crate::audio::microphone::restore_default_source_after_recording(
            self.previous_default_source.take(),
        );
        self.restore_output_volume();

        result
    }
}

impl Drop for AudioRecorder {
    fn drop(&mut self) {
        crate::audio::microphone::restore_default_source_after_recording(
            self.previous_default_source.take(),
        );
        self.restore_output_volume();
    }
}

struct WriterThreadCtx {
    app: AppHandle,
    recording_trigger: RecordingTrigger,
    /// Present when the session chunks its audio: the chunk sender.
    chunk_cfg: Option<Sender<ChunkJob>>,
    preview_link: Option<PreviewLink>,
    sample_rate: u32,
}

fn build_stream(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    writer: SharedWriter,
    ctx: WriterThreadCtx,
) -> Result<(cpal::Stream, JoinHandle<bool>)> {
    let (tx, rx) = mpsc::channel::<Vec<f32>>();

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build_stream_impl::<f32>(device, config, tx),
        cpal::SampleFormat::I16 => build_stream_impl::<i16>(device, config, tx),
        cpal::SampleFormat::I32 => build_stream_impl::<i32>(device, config, tx),
        f => Err(anyhow::anyhow!("Unsupported sample format: {:?}", f)),
    }?;

    let writer_thread = spawn_writer_thread(rx, writer, ctx);

    Ok((stream, writer_thread))
}

fn build_stream_impl<T>(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    tx: Sender<Vec<f32>>,
) -> Result<cpal::Stream>
where
    T: cpal::Sample + cpal::SizedSample + Send + 'static,
    f32: cpal::FromSample<T>,
{
    let channels = config.channels() as usize;

    let make_callback = || {
        let tx = tx.clone();
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            // Real-time audio callback: blocking here (disk IO, locks, IPC)
            // makes the OS drop microphone buffers, which is heard as
            // crackling. Only downmix and hand off to the writer thread.
            let mut mono: Vec<f32> = Vec::with_capacity(data.len() / channels);
            for frame in data.chunks_exact(channels) {
                let sample = if channels == 1 {
                    frame[0].to_sample::<f32>()
                } else {
                    frame.iter().map(|&s| s.to_sample::<f32>()).sum::<f32>() / channels as f32
                };
                mono.push(sample);
            }
            let _ = tx.send(mono);
        }
    };

    let stream = crate::audio::helpers::build_input_with_buffer_fallback(
        &config.clone().into(),
        |stream_config| {
            device.build_input_stream(
                stream_config,
                make_callback(),
                |err| error!("Stream error: {}", err),
                None,
            )
        },
    )?;

    Ok(stream)
}

fn spawn_writer_thread(
    rx: Receiver<Vec<f32>>,
    writer: SharedWriter,
    ctx: WriterThreadCtx,
) -> JoinHandle<bool> {
    let WriterThreadCtx {
        app,
        recording_trigger,
        chunk_cfg,
        preview_link,
        sample_rate,
    } = ctx;
    std::thread::spawn(move || {
        let stream_created_at = std::time::Instant::now();
        let mut first_buffer_logged = false;
        // State for simple RMS + EMA smoothing and throttled emission
        let mut acc_sum_squares: f32 = 0.0;
        let mut acc_count: usize = 0;
        let mut ema_level: f32 = 0.0;
        let alpha: f32 = 0.35; // smoothing factor
        let mut last_emit = std::time::Instant::now();

        let is_wake_word = recording_trigger == RecordingTrigger::WakeWord;
        let settings = crate::settings::load_settings(&app);
        let silence_auto_stop_ms = if settings.silence_timeout_ms == 0 {
            0
        } else {
            settings.silence_timeout_ms.clamp(500, 5000)
        };
        let mut silence_start: Option<std::time::Instant> = None;
        let mut silence_auto_stop_triggered = false;
        let mut has_speech_started = false;
        let mut silence_auto_stop_vad = AdaptiveVad::new();

        let mut chunker = chunk_cfg.map(|tx| Chunker::new(tx, sample_rate, preview_link.clone()));
        let mut last_keepalive = std::time::Instant::now();
        let mut heard_signal = false;
        let mut received_samples: usize = 0;

        while let Ok(mono) = rx.recv() {
            heard_signal = heard_signal || mono.iter().any(|s| *s != 0.0);
            received_samples += mono.len();
            if !first_buffer_logged {
                debug!(
                    "First audio buffer after {} ms",
                    stream_created_at.elapsed().as_millis()
                );
                first_buffer_logged = true;
            }
            if last_keepalive.elapsed() >= std::time::Duration::from_secs(30) {
                sound::prewarm(&app);
                last_keepalive = std::time::Instant::now();
            }

            {
                let mut recorder = writer.lock();
                if let Some(writer) = recorder.as_mut() {
                    for &sample in &mono {
                        // write to WAV
                        let sample_i16 = (sample * i16::MAX as f32) as i16;
                        if let Err(e) = writer.write_sample(sample_i16) {
                            error!("Error writing sample: {}", e);
                        }

                        // accumulate for RMS
                        acc_sum_squares += sample * sample;
                        acc_count += 1;
                    }
                }
            }

            if let Some(chunker) = chunker.as_mut() {
                chunker.push_samples(&mono);
            }

            // Throttle to ~30 FPS
            if last_emit.elapsed() >= std::time::Duration::from_millis(33) {
                if acc_count > 0 {
                    let rms = (acc_sum_squares / acc_count as f32).sqrt();
                    // Linear gain only, the frontend applies the non-linear stretch.
                    let mut level = (rms * 3.0).min(1.0);
                    if level < 0.005 {
                        level = 0.0;
                    }
                    // EMA smoothing
                    ema_level = alpha * level + (1.0 - alpha) * ema_level;
                    let _ = app.emit("mic-level", ema_level);
                    if let Some(overlay_window) = app.get_webview_window("recording_overlay") {
                        let _ = overlay_window.emit("mic-level", ema_level);
                    }

                    if is_wake_word && !silence_auto_stop_triggered && silence_auto_stop_ms > 0 {
                        match silence_auto_stop_vad.update(rms) {
                            VoiceActivity::Active => {
                                if !has_speech_started {
                                    debug!("Wake word auto-stop: speech detected (rms={:.4})", rms);
                                    has_speech_started = true;
                                }
                                silence_start = None;
                            }
                            VoiceActivity::Silent => {
                                if silence_start.is_none() {
                                    silence_start = Some(std::time::Instant::now());
                                    trace!("Wake word auto-stop: silence started (rms={:.4})", rms);
                                }
                                if let Some(start) = silence_start {
                                    if start.elapsed()
                                        >= std::time::Duration::from_millis(silence_auto_stop_ms)
                                    {
                                        silence_auto_stop_triggered = true;
                                        debug!(
                                            "Wake word auto-stop: stopping after {}ms silence",
                                            silence_auto_stop_ms
                                        );
                                        let app = app.clone();
                                        std::thread::spawn(move || {
                                            crate::shortcuts::force_stop_recording(&app);
                                        });
                                    }
                                }
                            }
                            VoiceActivity::NotStarted => {}
                        }
                    }

                    if let Some(chunker) = chunker.as_mut() {
                        chunker.on_throttle_tick(rms);
                    }

                    acc_sum_squares = 0.0;
                    acc_count = 0;
                } else {
                    let _ = app.emit("mic-level", 0.0f32);
                    if let Some(overlay_window) = app.get_webview_window("recording_overlay") {
                        let _ = overlay_window.emit("mic-level", 0.0f32);
                    }
                }
                last_emit = std::time::Instant::now();
            }
        }

        if let Some(chunker) = chunker {
            chunker.flush_remaining();
        }

        !heard_signal && received_samples >= sample_rate as usize * DIGITAL_SILENCE_MIN_SECS
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn start_beep_wait_adds_the_whole_warmup_right_after_the_prewarm() {
        assert_eq!(start_beep_wait(Duration::ZERO), Duration::from_millis(290));
    }

    #[test]
    fn start_beep_wait_adds_only_the_rest_of_the_warmup() {
        assert_eq!(
            start_beep_wait(Duration::from_millis(40)),
            Duration::from_millis(250)
        );
    }

    #[test]
    fn start_beep_wait_is_the_audible_beep_once_the_warmup_ended() {
        assert_eq!(
            start_beep_wait(Duration::from_millis(100)),
            Duration::from_millis(190)
        );
        assert_eq!(
            start_beep_wait(Duration::from_millis(800)),
            Duration::from_millis(190)
        );
    }

    #[test]
    fn should_wait_the_minimum_post_roll_when_one_capture_period_is_shorter() {
        assert_eq!(stop_post_roll(48_000), Duration::from_millis(200));
    }

    #[test]
    fn should_wait_one_whole_capture_period_when_it_exceeds_the_minimum() {
        assert_eq!(stop_post_roll(16_000), Duration::from_millis(256));
    }

    #[test]
    fn should_cap_the_post_roll_when_the_capture_period_is_too_long() {
        assert_eq!(stop_post_roll(8_000), Duration::from_millis(300));
    }
}
