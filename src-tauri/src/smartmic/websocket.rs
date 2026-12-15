use super::audio_bridge;
use super::input_bridge;
use super::pairing;
use super::types::{
    ClientMessage, ConnectedDevice, PairedDevice, ServerMessage, SmartMicMode, SmartMicState,
};
use axum::extract::ws::{Message, WebSocket};
use log::{debug, error, info, trace, warn};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Handle a WebSocket connection from a smartphone client
pub async fn handle_websocket(
    mut socket: WebSocket,
    token: String,
    app: Arc<tauri::AppHandle>,
    state: SmartMicState,
) {
    // Token already validated in server.rs before WebSocket upgrade

    // Create channel and device name BEFORE locking to avoid holding lock during await
    let (tx, mut rx) = mpsc::channel::<String>(256);
    let device_name = pairing::device_name_from_token(&token);

    // Check if another device is already connected
    let existing_device_name = {
        let connected = state.connected_device.lock();
        connected.as_ref().map(|d| d.name.clone())
    };

    if let Some(existing_name) = existing_device_name {
        // Inform the new device that another device is connected
        let msg = ServerMessage::DeviceAlreadyConnected {
            device_name: existing_name,
        };
        let _ = socket.send(Message::Text(msg.to_json().into())).await;

        // Wait for ForceConnect or connection close
        let force = loop {
            match socket.recv().await {
                Some(Ok(Message::Text(text))) => {
                    if let Ok(ClientMessage::ForceConnect) = serde_json::from_str(&text) {
                        break true;
                    }
                }
                Some(Ok(Message::Close(_))) | None => {
                    break false;
                }
                Some(Err(_)) => {
                    break false;
                }
                _ => continue,
            }
        };

        if !force {
            return;
        }

        // Disconnect the old device
        {
            let mut connected = state.connected_device.lock();
            if let Some(old_device) = connected.take() {
                let _ = old_device
                    .tx
                    .try_send(ServerMessage::ForceDisconnect.to_json());
                debug!("SmartMic force-disconnect: previous device replaced by a new connection");
            }
        }
    }

    // Register the new device
    {
        let mut connected = state.connected_device.lock();
        *connected = Some(ConnectedDevice {
            token: token.clone(),
            name: device_name.clone(),
            tx: tx.clone(),
        });
    }

    // Update paired device last_connected timestamp
    {
        let device = PairedDevice {
            token: token.clone(),
            name: device_name,
            last_connected: chrono::Utc::now().to_rfc3339(),
            created_at: String::new(),
        };
        if let Err(e) = pairing::add_paired_device(&state, &app, device) {
            warn!("Failed to update paired device: {}", e);
        }
    }

    debug!("SmartMic device connected");

    // Send initial status
    let status_msg = ServerMessage::Status { recording: false };
    let _ = socket
        .send(Message::Text(status_msg.to_json().into()))
        .await;

    // Send available LLM modes
    let llm_mode_names = crate::llm::helpers::load_llm_connect_settings(&app).mode_names();
    let modes_msg = ServerMessage::Modes {
        modes: llm_mode_names,
    };
    let _ = socket.send(Message::Text(modes_msg.to_json().into())).await;

    let mut is_recording = false;
    let mut last_mic_level_time = std::time::Instant::now();

    let mut ping_interval = tokio::time::interval(Duration::from_secs(30));
    let mut last_activity = Instant::now();

    // Rate limiting: max 100 text messages per second per connection
    const RATE_LIMIT_MAX: u32 = 100;
    let mut rate_limit_count: u32 = 0;
    let mut rate_limit_window = Instant::now();

    // Main loop: handle incoming messages and outgoing messages
    loop {
        tokio::select! {
            // Outgoing messages from server to client
            msg = rx.recv() => {
                match msg {
                    Some(text) => {
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
            // Incoming messages from client
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        last_activity = Instant::now();

                        // Rate limiting: reset counter each second, drop excess messages
                        if rate_limit_window.elapsed() >= Duration::from_secs(1) {
                            rate_limit_count = 0;
                            rate_limit_window = Instant::now();
                        }
                        rate_limit_count += 1;
                        if rate_limit_count > RATE_LIMIT_MAX {
                            if rate_limit_count == RATE_LIMIT_MAX + 1 {
                                warn!("SmartMic rate limit hit, dropping messages");
                            }
                            continue;
                        }

                        match serde_json::from_str::<ClientMessage>(&text) {
                            Ok(client_msg) => {
                                if matches!(client_msg, ClientMessage::RecStart { .. }) {
                                    last_mic_level_time = std::time::Instant::now();
                                }
                                handle_client_message(
                                    &client_msg,
                                    &app,
                                    &state,
                                    &tx,
                                    &mut is_recording,
                                    &token,
                                ).await;
                            }
                            Err(e) => {
                                warn!("Failed to parse SmartMic client message: {}", e);
                            }
                        }
                    }
                    Some(Ok(Message::Binary(data))) => {
                        last_activity = Instant::now();
                        if data.is_empty() {
                            continue;
                        }
                        // Check header byte 0x01 for audio data
                        if data[0] == 0x01 && is_recording {
                            let payload = &data[1..];
                            let mut buffer = state.recording_buffer.lock();
                            let accepted = audio_bridge::accumulate_pcm(&mut buffer, payload);

                            if !accepted {
                                drop(buffer);
                                is_recording = false;
                                finalize_and_process(&app, &state, &tx);
                                let status_msg = ServerMessage::Status { recording: false };
                                let _ = tx.try_send(status_msg.to_json());
                                crate::audio::notify_recording_limit(&app);
                            } else {
                                // Send mic level periodically (every 100ms max)
                                if last_mic_level_time.elapsed() >= std::time::Duration::from_millis(100) {
                                    let level = audio_bridge::calculate_rms(&buffer[buffer.len().saturating_sub(1600)..]);
                                    let level_msg = ServerMessage::MicLevel { level };
                                    let _ = tx.try_send(level_msg.to_json());
                                    last_mic_level_time = std::time::Instant::now();
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        break;
                    }
                    Some(Ok(_)) => {
                        last_activity = Instant::now();
                    }
                    Some(Err(e)) => {
                        warn!("SmartMic WebSocket error: {}", e);
                        break;
                    }
                }
            }
            // Ping keepalive: detect dead connections
            _ = ping_interval.tick() => {
                if last_activity.elapsed() > Duration::from_secs(60) {
                    debug!("SmartMic WebSocket timeout, device inactive for 60s, closing connection");
                    break;
                }
                if socket.send(Message::Ping(vec![].into())).await.is_err() {
                    break;
                }
            }
        }
    }

    // Cleanup on disconnect
    debug!("SmartMic device disconnected");

    // Cancel any ongoing recording
    if is_recording {
        let mut buffer = state.recording_buffer.lock();
        buffer.clear();
    }

    // Remove connected device only if it's still us
    {
        let mut connected = state.connected_device.lock();
        if let Some(ref device) = *connected {
            if device.token == token {
                *connected = None;
            }
        }
    }
}

/// Handle a parsed client message
async fn handle_client_message(
    msg: &ClientMessage,
    app: &Arc<tauri::AppHandle>,
    state: &SmartMicState,
    tx: &mpsc::Sender<String>,
    is_recording: &mut bool,
    connection_token: &str,
) {
    match msg {
        ClientMessage::MouseMove { dx, dy } => {
            if let Err(e) = input_bridge::move_mouse(*dx, *dy) {
                warn!("SmartMic mouse move failed: {}", e);
            }
        }
        ClientMessage::Click { button } => {
            if let Err(e) = input_bridge::click(button) {
                warn!("SmartMic click failed: {}", e);
            }
        }
        ClientMessage::Scroll { dy } => {
            if let Err(e) = input_bridge::scroll(*dy) {
                warn!("SmartMic scroll failed: {}", e);
            }
        }
        ClientMessage::KeyPress { key } => {
            if let Err(e) = input_bridge::key_press(key) {
                warn!("SmartMic key press failed: {}", e);
            }
        }
        ClientMessage::RecStart {
            mode,
            paste,
            lang_a,
            lang_b,
        } => {
            let paste = *paste;
            *is_recording = true;
            // Clear buffer
            {
                let mut buffer = state.recording_buffer.lock();
                buffer.clear();
            }
            // Set mode and paste flag
            {
                let mut rec_mode = state.recording_mode.lock();
                *rec_mode = SmartMicMode::from_client(mode, lang_a.clone(), lang_b.clone());
            }
            state
                .paste_enabled
                .store(paste, std::sync::atomic::Ordering::SeqCst);

            let status_msg = ServerMessage::Status { recording: true };
            let _ = tx.try_send(status_msg.to_json());
            debug!(
                "SmartMic recording started (mode: {}, paste: {})",
                mode, paste
            );
        }
        ClientMessage::RecStop => {
            *is_recording = false;

            let status_msg = ServerMessage::Status { recording: false };
            let _ = tx.try_send(status_msg.to_json());

            finalize_and_process(app, state, tx);
        }
        ClientMessage::RecCancel => {
            *is_recording = false;
            {
                let mut buffer = state.recording_buffer.lock();
                buffer.clear();
            }
            let status_msg = ServerMessage::Status { recording: false };
            let _ = tx.try_send(status_msg.to_json());
            info!("SmartMic recording cancelled");
        }
        ClientMessage::Pair { token: _ } => {
            // Ignore token from client message — use the authenticated connection token
            let device = PairedDevice {
                token: connection_token.to_string(),
                name: pairing::device_name_from_token(connection_token),
                last_connected: chrono::Utc::now().to_rfc3339(),
                created_at: chrono::Utc::now().to_rfc3339(),
            };
            if let Err(e) = pairing::add_paired_device(state, app, device) {
                warn!("SmartMic: Failed to persist paired device: {}", e);
            }
        }
        ClientMessage::ForceConnect => {
            // ForceConnect is handled during connection phase, ignore if received during normal operation
        }
    }
}

/// Map a language code to its English name for translation prompts.
fn lang_code_to_name(code: &str) -> &'static str {
    match code {
        "bg" => "Bulgarian",
        "hr" => "Croatian",
        "cs" => "Czech",
        "da" => "Danish",
        "nl" => "Dutch",
        "en" => "English",
        "et" => "Estonian",
        "fi" => "Finnish",
        "fr" => "French",
        "de" => "German",
        "el" => "Greek",
        "hu" => "Hungarian",
        "it" => "Italian",
        "lv" => "Latvian",
        "lt" => "Lithuanian",
        "mt" => "Maltese",
        "pl" => "Polish",
        "pt" => "Portuguese",
        "ro" => "Romanian",
        "ru" => "Russian",
        "sk" => "Slovak",
        "sl" => "Slovenian",
        "es" => "Spanish",
        "sv" => "Swedish",
        "uk" => "Ukrainian",
        _ => "Unknown",
    }
}

fn finalize_and_process(
    app: &Arc<tauri::AppHandle>,
    state: &SmartMicState,
    tx: &mpsc::Sender<String>,
) {
    let buffer: Vec<i16> = {
        let mut buf = state.recording_buffer.lock();
        std::mem::take(&mut *buf)
    };

    if buffer.is_empty() {
        debug!("SmartMic recording stopped with empty buffer, skipping transcription");
        return;
    }

    let smartmic_mode = {
        let mode = state.recording_mode.lock();
        mode.clone()
    };

    let sample_rate = {
        let sr = state.sample_rate.lock();
        *sr
    };

    debug!(
        "SmartMic recording stopped, processing {} samples (mode: {:?})",
        buffer.len(),
        smartmic_mode
    );

    let app_clone = app.clone();
    let tx_clone = tx.clone();
    let should_paste = state
        .paste_enabled
        .load(std::sync::atomic::Ordering::SeqCst);

    tokio::task::spawn_blocking(move || {
        process_recording(
            app_clone,
            tx_clone,
            buffer,
            smartmic_mode,
            sample_rate,
            should_paste,
        );
    });
}

/// Process a completed SmartMic recording: resample, transcribe, optionally paste, and notify.
fn process_recording(
    app: Arc<tauri::AppHandle>,
    tx: mpsc::Sender<String>,
    buffer: Vec<i16>,
    mode: SmartMicMode,
    sample_rate: u32,
    should_paste: bool,
) {
    let processing_started = Instant::now();
    let audio_secs = buffer.len() as f64 / f64::from(sample_rate.max(1));
    let mode_label = match &mode {
        SmartMicMode::Stt => "standard",
        SmartMicMode::Llm(_) => "llm",
        SmartMicMode::Translation { .. } => "translation",
    };
    let chunks = audio_bridge::split_into_chunks(buffer, sample_rate);

    // For Translation and LLM modes: always transcribe in Standard mode first,
    // then apply the LLM prompt once on the full joined text.
    let recording_mode = match &mode {
        SmartMicMode::Translation { .. } | SmartMicMode::Llm(_) => {
            crate::audio::types::RecordingMode::Standard
        }
        _ => mode.to_recording_mode(),
    };

    // Switch LLM mode if needed (not for Translation)
    if let SmartMicMode::Llm(idx) = &mode {
        crate::llm::llm::switch_active_mode(&app, *idx);
    }

    // Ensure engine is loaded
    if let Err(e) = crate::audio::preload_engine(&app) {
        error!("SmartMic: Failed to preload engine: {}", e);
        let err_msg = ServerMessage::Error {
            message: "Transcription failed: model not available".to_string(),
        };
        let _ = tx.try_send(err_msg.to_json());
        return;
    }

    let mut parts: Vec<String> = Vec::with_capacity(chunks.len());
    for samples in chunks {
        match crate::audio::pipeline::process_recording_from_samples(&app, samples, recording_mode)
        {
            Ok(text) => {
                if !text.is_empty() {
                    parts.push(text);
                }
            }
            Err(e) => {
                error!("SmartMic transcription failed: {}", e);
                let err_msg = ServerMessage::Error {
                    message: "Transcription failed".to_string(),
                };
                let _ = tx.try_send(err_msg.to_json());
                return;
            }
        }
    }

    let text = parts.join(" ");
    let status = if text.is_empty() { "empty" } else { "ok" };
    trace!("SmartMic transcription result: {}", text);

    let (text, llm_failed) = if let SmartMicMode::Llm(_) = &mode {
        match crate::audio::pipeline::apply_llm_to_full_text(&app, text.clone()) {
            Ok(processed) => processed,
            Err(e) => {
                warn!(
                    "SmartMic: LLM post-processing failed, using raw transcription: {}",
                    e
                );
                (text, true)
            }
        }
    } else {
        (text, false)
    };

    let (trans_msg, llm_failed) = match &mode {
        SmartMicMode::Translation { lang_a, lang_b } => {
            build_translation_message(&app, text, lang_a, lang_b)
        }
        _ => {
            if !text.is_empty() && should_paste {
                if let Err(e) = crate::clipboard::paste(&text, &app) {
                    error!("SmartMic: Failed to paste text: {}", e);
                }
            }
            (
                ServerMessage::Transcription {
                    text,
                    detected_lang: None,
                    translated_text: None,
                    target_lang: None,
                },
                llm_failed,
            )
        }
    };

    let _ = tx.try_send(trans_msg.to_json());
    crate::utils::memory::release_freed_memory();
    let status = match llm_failed {
        true => "llm_error",
        false => status,
    };
    crate::audio::helpers::log_dictation_done(
        mode_label,
        "smartmic",
        audio_secs,
        processing_started,
        status,
    );
}

/// Build the server response for a Translation-mode recording. Asks the LLM
/// to detect the source language among the pair AND translate to the other one
/// in a single call. The LLM response is expected as two lines:
///   line 1: the detected language code (either `lang_a` or `lang_b`)
///   line 2: the translated text
/// If the format is not respected, the full response is returned as the
/// translation with no detected/target language.
fn build_translation_message(
    app: &Arc<tauri::AppHandle>,
    text: String,
    lang_a: &str,
    lang_b: &str,
) -> (ServerMessage, bool) {
    if text.trim().is_empty() {
        return (
            ServerMessage::Transcription {
                text,
                detected_lang: None,
                translated_text: None,
                target_lang: None,
            },
            false,
        );
    }

    let system_prompt = format!(
        "You are a translator. The user's text is either in {name_a} ({lang_a}) or in {name_b} ({lang_b}). Detect which language it is, then translate it to the OTHER language.\n\nReply with EXACTLY two lines, nothing else:\nLine 1: the detected language code, either \"{lang_a}\" or \"{lang_b}\".\nLine 2: the translation.\n\nNo explanations, no quotes, no preamble, no markdown.",
        name_a = lang_code_to_name(lang_a),
        name_b = lang_code_to_name(lang_b),
        lang_a = lang_a,
        lang_b = lang_b,
    );

    let llm_response = match tauri::async_runtime::block_on(crate::llm::process_with_active_mode(
        app,
        system_prompt,
        text.clone(),
    )) {
        Ok(resp) => {
            trace!("SmartMic translation raw response: {}", resp);
            Some(resp)
        }
        Err(e) => {
            error!("SmartMic translation failed: {}", e);
            None
        }
    };

    let llm_failed = llm_response.is_none();
    let (detected_lang, translated_text, target_lang) = match llm_response {
        None => (None, None, None),
        Some(resp) => parse_translation_response(&resp, lang_a, lang_b),
    };

    (
        ServerMessage::Transcription {
            text,
            detected_lang,
            translated_text,
            target_lang,
        },
        llm_failed,
    )
}

/// Parse the two-line LLM response into (detected, translated, target).
/// Falls back to (None, Some(full_trimmed), None) if the format is not
/// respected or the first line does not match one of the candidate codes.
fn parse_translation_response(
    response: &str,
    lang_a: &str,
    lang_b: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    let trimmed = response.trim();
    if trimmed.is_empty() {
        return (None, None, None);
    }

    if let Some((first_line, rest)) = trimmed.split_once('\n') {
        let code = first_line.trim();
        let translated = rest.trim().to_string();
        if !translated.is_empty() {
            if code == lang_a {
                return (
                    Some(lang_a.to_string()),
                    Some(translated),
                    Some(lang_b.to_string()),
                );
            }
            if code == lang_b {
                return (
                    Some(lang_b.to_string()),
                    Some(translated),
                    Some(lang_a.to_string()),
                );
            }
        }
    }

    // Format not respected: return the raw response as translation, no detection.
    (None, Some(trimmed.to_string()), None)
}
