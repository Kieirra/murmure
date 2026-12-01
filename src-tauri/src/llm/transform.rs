use log::{debug, error, warn};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const MODIFIER_RELEASE_DELAY: Duration = Duration::from_millis(200);

static TRANSFORM_ACTIVE: AtomicBool = AtomicBool::new(false);
static TRANSFORM_CANCEL_GEN: AtomicU64 = AtomicU64::new(0);

pub fn is_transform_active() -> bool {
    TRANSFORM_ACTIVE.load(Ordering::SeqCst)
}

pub fn cancel_transform() {
    TRANSFORM_CANCEL_GEN.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
pub fn is_transform_processing() -> bool {
    is_transform_active()
}

pub fn spawn_transform_selection(app: &AppHandle, index: usize) {
    if crate::shortcuts::shortcuts::ensure_llm_mode_ready(app, index, true).is_err() {
        return;
    }
    let app_for_thread = app.clone();
    std::thread::spawn(move || {
        transform_selection_with_mode(&app_for_thread, index);
    });
}

pub fn transform_selection_with_mode(app: &AppHandle, index: usize) {
    if TRANSFORM_ACTIVE
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        debug!("Transform: already running, request ignored");
        return;
    }
    let my_cancel = TRANSFORM_CANCEL_GEN.load(Ordering::SeqCst);

    crate::audio::sound::prewarm(app);
    crate::audio::sound::play_sound(app, crate::audio::sound::Sound::StartRecording);

    let _ = app.emit("transform-processing-start", ());

    crate::overlay::overlay::begin_overlay_session(app);

    crate::shortcuts::wait_for_modifiers_released();

    std::thread::sleep(MODIFIER_RELEASE_DELAY);

    let selection = match crate::clipboard::get_selected_text(app) {
        Ok(text) if !text.trim().is_empty() => text,
        Ok(_) => {
            debug!("Transform: no selection captured");
            let _ = app.emit("transform-selection-empty", ());
            end_transform(app);
            hide_overlay_after_transform(app);
            return;
        }
        Err(e) => {
            error!("Transform: failed to capture selection: {}", e);
            let _ = app.emit("llm-error", e);
            end_transform(app);
            crate::overlay::overlay::hide_overlay_after_error(app);
            return;
        }
    };

    let settings = crate::llm::helpers::load_llm_connect_settings(app);
    let Some(llm_mode) = settings.modes.get(index) else {
        debug!("Transform: mode {} missing", index + 1);
        end_transform(app);
        hide_overlay_after_transform(app);
        return;
    };
    let prompt_name = llm_mode.name.clone();

    crate::llm::switch_active_mode_silent(app, index);

    let outcome = tauri::async_runtime::block_on(crate::llm::unless_cancelled(
        crate::llm::post_process_with_llm(app, selection, false),
        &|| TRANSFORM_CANCEL_GEN.load(Ordering::SeqCst) != my_cancel,
    ));
    end_transform(app);
    let Some(result) = outcome else {
        return;
    };

    match result {
        Ok(text) => {
            let keeps_overlay_for_panel = !crate::settings::load_settings(app).auto_insert
                && crate::overlay::overlay::should_show_result_panel(app, "transform", &text);
            if !keeps_overlay_for_panel {
                hide_overlay_after_transform(app);
            }
            crate::audio::sound::play_sound(app, crate::audio::sound::Sound::StopRecording);
            if let Err(e) = crate::clipboard::paste(&text, app) {
                error!("Transform: failed to paste result: {}", e);
            }
            // Runs after end_transform: while is_transform_active() holds, the
            // panel expiry could not hide the overlay.
            crate::overlay::overlay::show_result_panel_if_allowed(app, "transform", &text, || {
                Some(prompt_name)
            });
            if let Err(e) = crate::history::add_transcription(app, text) {
                warn!("Transform: failed to save to history: {}", e);
            }
        }
        Err(e) => {
            error!("Transform: LLM processing failed: {}", e);
            let _ = app.emit("llm-error", e);
            crate::overlay::overlay::hide_overlay_after_error(app);
        }
    }
}

fn end_transform(app: &AppHandle) {
    TRANSFORM_ACTIVE.store(false, Ordering::SeqCst);
    let _ = app.emit("transform-processing-end", ());
}

fn hide_overlay_after_transform(app: &AppHandle) {
    let s = crate::settings::load_settings(app);
    if s.overlay_mode.as_str() != "always" {
        crate::overlay::overlay::hide_recording_overlay(app);
    }
}
