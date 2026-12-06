use crate::settings;
use enigo::Mouse;
use log::{debug, error, warn};
use parking_lot::Mutex;
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindowBuilder};

#[cfg(target_os = "linux")]
use crate::overlay::layer_shell::{self, Edge};
#[cfg(target_os = "linux")]
use std::sync::atomic::AtomicBool;

// Cold-start handoff: the webview consumes this on mount when the
// flash shortcut fires before the overlay window exists. Ignored on
// the hot path (the `mode-flash` event is emitted directly).
#[derive(Default)]
pub struct PendingFlashState(pub Mutex<Option<String>>);

pub const MIN_RESULT_PANEL_SECS: u64 = 2;
pub const MAX_RESULT_PANEL_SECS: u64 = 15;
// Mirrors DISMISS_MS in src/overlay/use-overlay-error.ts: the overlay must
// outlive the error toast it renders.
const ERROR_OVERLAY_LINGER: Duration = Duration::from_millis(4000);
pub(crate) const OVERLAY_MOUNT_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalResultPayload {
    pub text: String,
    pub prompt_name: Option<String>,
    pub mode: String,
}

// Same cold-start handoff as PendingFlashState: when the overlay window
// has to be recreated, the `final-result` event fires before the webview
// mounts, so the payload has to survive until it is consumed on mount.
static PENDING_RESULT: Mutex<Option<FinalResultPayload>> = Mutex::new(None);
static RESULT_PANEL_GENERATION: AtomicU64 = AtomicU64::new(0);

const OVERLAY_HEIGHT: f64 = 200.0;
const OVERLAY_WIDTH: f64 = 350.0;
const OVERLAY_TOP_OFFSET_PCT: f64 = 0.05;
const OVERLAY_BOTTOM_OFFSET_PCT: f64 = 0.05;

#[cfg(target_os = "macos")]
const NS_WINDOW_COLLECTION_BEHAVIOR_CAN_JOIN_ALL_SPACES: usize = 1 << 0;
#[cfg(target_os = "macos")]
const NS_WINDOW_COLLECTION_BEHAVIOR_STATIONARY: usize = 1 << 4;
#[cfg(target_os = "macos")]
const NS_WINDOW_COLLECTION_BEHAVIOR_FULL_SCREEN_AUXILIARY: usize = 1 << 8;

// Read by the clipboard paste path via `millis_since_last_overlay_hide`
// to decide whether KWin still needs extra time to restore focus.
static OVERLAY_LAST_HIDE_MS: AtomicU64 = AtomicU64::new(0);

// Reset on every destroy to mirror the actual GTK window lifecycle.
#[cfg(target_os = "linux")]
static GTK_LAYER_SHELL_ACTIVE: AtomicBool = AtomicBool::new(false);

fn is_layer_shell_active() -> bool {
    #[cfg(target_os = "linux")]
    {
        GTK_LAYER_SHELL_ACTIVE.load(Ordering::Relaxed)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

// 32 px approximates the 5% offset used by the Tauri-native fallback.
#[cfg(target_os = "linux")]
const OVERLAY_LAYER_SHELL_MARGIN_PX: i32 = 32;

// Left/Right anchors both false: the compositor centres the surface horizontally.
#[cfg(target_os = "linux")]
fn apply_gtk_layer_shell_anchors(overlay_window: &tauri::WebviewWindow) {
    let s = settings::load_settings(overlay_window.app_handle());
    let anchor_top = s.overlay_position == "top";
    layer_shell::set_anchor(overlay_window, Edge::Top, anchor_top);
    layer_shell::set_anchor(overlay_window, Edge::Bottom, !anchor_top);
    layer_shell::set_anchor(overlay_window, Edge::Left, false);
    layer_shell::set_anchor(overlay_window, Edge::Right, false);
    // Reset inactive edge to avoid stale margin on toggle.
    let (top_margin, bottom_margin) = if anchor_top {
        (OVERLAY_LAYER_SHELL_MARGIN_PX, 0)
    } else {
        (0, OVERLAY_LAYER_SHELL_MARGIN_PX)
    };
    layer_shell::set_margin(overlay_window, Edge::Top, top_margin);
    layer_shell::set_margin(overlay_window, Edge::Bottom, bottom_margin);
}

// Must be called on the GTK main thread.
#[cfg(target_os = "linux")]
fn init_gtk_layer_shell(overlay_window: &tauri::WebviewWindow) -> bool {
    if layer_shell::is_disabled_by_env() {
        debug!("gtk-layer-shell disabled via MURMURE_NO_GTK_LAYER_SHELL");
        return false;
    }
    if !layer_shell::is_supported() {
        return false;
    }
    if !layer_shell::init_for_window(overlay_window) {
        return false;
    }
    apply_gtk_layer_shell_anchors(overlay_window);
    true
}

fn now_unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// Returns `u64::MAX` when the overlay has never been hidden this
// session so callers can use a plain `< threshold` comparison.
pub fn millis_since_last_overlay_hide() -> u64 {
    let hide = OVERLAY_LAST_HIDE_MS.load(Ordering::Relaxed);
    if hide == 0 {
        u64::MAX
    } else {
        now_unix_millis().saturating_sub(hide)
    }
}

fn get_cursor_monitor(app_handle: &AppHandle) -> Option<tauri::Monitor> {
    // Wayland hides cursor coords from non-privileged clients, skip
    // the probe and let get_active_monitor pick the primary monitor.
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            return None;
        }
    }

    let mouse_location = crate::utils::enigo_session::with_enigo(app_handle, |enigo| {
        enigo.location().map_err(|e| e.to_string())
    })
    .ok()?;

    let monitors = match app_handle.available_monitors() {
        Ok(m) => m,
        Err(_) => return None,
    };
    monitors
        .into_iter()
        .find(|monitor| is_mouse_within_monitor_bounds(mouse_location, monitor))
}

#[cfg(not(target_os = "macos"))]
fn is_mouse_within_monitor_bounds(mouse_pos: (i32, i32), monitor: &tauri::Monitor) -> bool {
    is_mouse_within_monitor(mouse_pos, monitor.position(), monitor.size())
}

#[cfg(target_os = "macos")]
fn is_mouse_within_monitor_bounds(mouse_pos: (i32, i32), monitor: &tauri::Monitor) -> bool {
    let scale = monitor.scale_factor();
    let position = PhysicalPosition::new(
        (monitor.position().x as f64 / scale) as i32,
        (monitor.position().y as f64 / scale) as i32,
    );
    let size = PhysicalSize::new(
        (monitor.size().width as f64 / scale) as u32,
        (monitor.size().height as f64 / scale) as u32,
    );
    is_mouse_within_monitor(mouse_pos, &position, &size)
}

fn get_active_monitor(app_handle: &AppHandle) -> Option<tauri::Monitor> {
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            // Wayland blocks cursor-position probing; anchor to the
            // main window's monitor instead.
            if let Some(main_window) = app_handle.get_webview_window("main") {
                if let Ok(Some(monitor)) = main_window.current_monitor() {
                    return Some(monitor);
                }
            }
            return app_handle
                .available_monitors()
                .ok()
                .and_then(|m| m.into_iter().next());
        }
    }

    get_cursor_monitor(app_handle)
        .or_else(|| app_handle.primary_monitor().ok().flatten())
        .or_else(|| {
            warn!("No cursor or primary monitor found, using first available monitor");
            app_handle
                .available_monitors()
                .ok()
                .and_then(|m| m.into_iter().next())
        })
}

fn is_mouse_within_monitor(
    mouse_pos: (i32, i32),
    monitor_pos: &PhysicalPosition<i32>,
    monitor_size: &PhysicalSize<u32>,
) -> bool {
    let (mouse_x, mouse_y) = mouse_pos;
    let PhysicalPosition {
        x: monitor_x,
        y: monitor_y,
    } = *monitor_pos;
    let PhysicalSize {
        width: monitor_width,
        height: monitor_height,
    } = *monitor_size;
    mouse_x >= monitor_x
        && mouse_x < (monitor_x + monitor_width as i32)
        && mouse_y >= monitor_y
        && mouse_y < (monitor_y + monitor_height as i32)
}

fn calculate_overlay_geometry(app_handle: &AppHandle) -> Option<(i32, i32, u32, u32)> {
    if let Some(monitor) = get_active_monitor(app_handle) {
        let monitor_size = monitor.size();
        let monitor_pos = monitor.position();
        let active_scale = monitor.scale_factor();

        // Wayland compositors own layer-shell surface sizing; an inflated
        // size is unpredictable there, so keep the active monitor's scale.
        #[cfg(target_os = "linux")]
        let prefer_active_scale = crate::utils::platform::is_wayland_session();
        #[cfg(not(target_os = "linux"))]
        let prefer_active_scale = false;

        // Mixed-DPI multi-monitor: sizing below the render devicePixelRatio
        // shrinks the logical viewport under the fixed-width text box, clipping it.
        let scale = if prefer_active_scale {
            active_scale
        } else {
            app_handle
                .available_monitors()
                .map(|monitors| {
                    monitors
                        .iter()
                        .map(|m| m.scale_factor())
                        .fold(active_scale, f64::max)
                })
                .unwrap_or(active_scale)
        };

        let work_w = monitor_size.width as f64;
        let work_h = monitor_size.height as f64;
        let work_x = monitor_pos.x as f64;
        let work_y = monitor_pos.y as f64;

        let s = settings::load_settings(app_handle);
        let overlay_w = OVERLAY_WIDTH.max(s.streaming_text_width as f64) * scale;
        let overlay_h = OVERLAY_HEIGHT * scale;

        let x = work_x + (work_w - overlay_w) / 2.0;
        let y = match s.overlay_position.as_str() {
            "top" => work_y + work_h * OVERLAY_TOP_OFFSET_PCT,
            _ => work_y + work_h * (1.0 - OVERLAY_BOTTOM_OFFSET_PCT) - overlay_h,
        };
        return Some((x as i32, y as i32, overlay_w as u32, overlay_h as u32));
    }
    None
}

pub fn create_recording_overlay(app_handle: &AppHandle) {
    let Some((x, y, w, h)) = calculate_overlay_geometry(app_handle) else {
        warn!("Could not determine overlay geometry (no monitor found), skipping overlay creation");
        return;
    };
    let res = WebviewWindowBuilder::new(
        app_handle,
        "recording_overlay",
        tauri::WebviewUrl::App("src/overlay/index.html".into()),
    )
    .title("Recording")
    .resizable(false)
    .shadow(false)
    .maximizable(false)
    .minimizable(false)
    .closable(false)
    // macOS only: without this the first click on the cancel button is
    // consumed by window activation while another app has focus.
    .accept_first_mouse(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .transparent(true)
    .focusable(false)
    .visible(false)
    .build();
    match res {
        Ok(window) => {
            let _ =
                window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }));
            let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                width: w,
                height: h,
            }));
            #[cfg(target_os = "linux")]
            {
                let active = init_gtk_layer_shell(&window);
                GTK_LAYER_SHELL_ACTIVE.store(active, Ordering::Relaxed);
                if active {
                    debug!("Recording overlay initialised with gtk-layer-shell");
                }
            }
            #[cfg(target_os = "macos")]
            match window.ns_window() {
                Ok(ptr) if !ptr.is_null() => {
                    let ns_window = ptr as *mut objc2::runtime::AnyObject;
                    let behavior = NS_WINDOW_COLLECTION_BEHAVIOR_CAN_JOIN_ALL_SPACES
                        | NS_WINDOW_COLLECTION_BEHAVIOR_STATIONARY
                        | NS_WINDOW_COLLECTION_BEHAVIOR_FULL_SCREEN_AUXILIARY;
                    unsafe {
                        let _: () = objc2::msg_send![ns_window, setCollectionBehavior: behavior];
                    }
                }
                _ => warn!("Recording overlay: no ns_window, collection behavior not set"),
            }
            debug!("Recording overlay window created (hidden)");
        }
        Err(e) => {
            error!("Failed to create recording overlay window: {}", e);
        }
    }
}

fn ensure_overlay(app_handle: &AppHandle) {
    if app_handle.get_webview_window("recording_overlay").is_none() {
        create_recording_overlay(app_handle);
    }
}

// Windows/macOS: keep the hidden overlay alive to skip WebView2/WebKit
// 200-400ms cold-start every recording.
// Linux/GTK: destroy after warmup, stale-frame artifacts otherwise.
pub fn warmup_overlay(app_handle: &AppHandle) {
    create_recording_overlay(app_handle);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    if let Some(window) = app_handle.get_webview_window("recording_overlay") {
        if let Err(e) = window.destroy() {
            warn!("recording_overlay destroy during warmup failed: {}", e);
        }
        // The destroy drops the GTK surface that init_gtk_layer_shell just
        // configured; reset the flag so the next create_recording_overlay
        // observes the real state.
        #[cfg(target_os = "linux")]
        GTK_LAYER_SHELL_ACTIVE.store(false, Ordering::Relaxed);
    }
}

fn emit_recording_mode(app_handle: &AppHandle) {
    let Some(window) = app_handle.get_webview_window("recording_overlay") else {
        return;
    };
    let state = app_handle.state::<crate::audio::types::AudioState>();
    let _ = window.emit("recording-mode", state.get_recording_mode().as_str());
}

fn present_recording_overlay(app_handle: &AppHandle) {
    invalidate_result_panel();
    update_overlay_position(app_handle);
    let Some(window) = app_handle.get_webview_window("recording_overlay") else {
        warn!("recording_overlay window not found on present_recording_overlay");
        return;
    };
    emit_recording_mode(app_handle);
    let _ = window.show();
    let _ = window.set_always_on_top(true);
    crate::overlay::input_region::on_overlay_shown(&window);
}

// Entry point of every dictation and transform session. In "always" mode the
// window is already visible, so `show_recording_overlay` alone would never run
// and a displayed result panel would keep the overlay for itself indefinitely.
pub fn begin_overlay_session(app_handle: &AppHandle) {
    invalidate_result_panel();
    clear_pending_flash(app_handle);
    if settings::load_settings(app_handle).overlay_mode.as_str() == "hidden" {
        emit_recording_mode(app_handle);
        return;
    }
    show_recording_overlay(app_handle);
}

pub fn release_overlay_for_recording(app_handle: &AppHandle) {
    invalidate_result_panel();
    clear_pending_flash(app_handle);
    if settings::load_settings(app_handle).overlay_mode.as_str() == "recording" {
        if let Some(window) = app_handle.get_webview_window("recording_overlay") {
            if window.is_visible().unwrap_or(false) {
                hide_recording_overlay(app_handle);
            }
        }
    }
    emit_recording_mode(app_handle);
}

pub fn show_recording_overlay(app_handle: &AppHandle) {
    // Skip the destroy/recreate dance when gtk-layer-shell is active:
    // the compositor manages mapping cleanly and we'd lose init state.
    // Otherwise (X11 fallback), destroy to avoid stale GTK transparent frames.
    // A visible window carries no stale frame, and destroying it would race
    // the recreate: `destroy` is async, so `ensure_overlay` would observe the
    // dying handle and skip. Present it in place instead.
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    if !is_layer_shell_active() {
        if let Some(window) = app_handle.get_webview_window("recording_overlay") {
            if !window.is_visible().unwrap_or(false) {
                if let Err(e) = window.destroy() {
                    warn!("recording_overlay destroy before show failed: {}", e);
                }
                #[cfg(target_os = "linux")]
                GTK_LAYER_SHELL_ACTIVE.store(false, Ordering::Relaxed);
            }
        }
    }

    present_on_main_thread(app_handle, present_recording_overlay);
}

// Always dispatch to main thread to avoid GTK threading assertions (SIGABRT)
// when called from the shortcut handler thread.
fn present_on_main_thread(app_handle: &AppHandle, present: fn(&AppHandle)) {
    let app_for_thread = app_handle.clone();
    std::thread::spawn(move || {
        let app_for_main = app_for_thread.clone();
        if let Err(e) = app_for_thread.run_on_main_thread(move || {
            present(&app_for_main);
        }) {
            error!("recording_overlay show scheduling failed: {}", e);
        }
    });
}

// Never destroys: the result panel runs while the overlay is still visible
// on X11, and `destroy` is async, so the recreate would observe the dying
// handle and skip. `update_overlay_position` recreates only when the window
// is already gone (Wayland hid it before the paste).
fn present_result_overlay(app_handle: &AppHandle) {
    update_overlay_position(app_handle);
    let Some(window) = app_handle.get_webview_window("recording_overlay") else {
        warn!("recording_overlay window not found on present_result_overlay");
        return;
    };
    let pending = PENDING_RESULT.lock().clone();
    if let Some(payload) = pending {
        let _ = window.emit("final-result", payload);
    }
    let _ = window.show();
    let _ = window.set_always_on_top(true);
    crate::overlay::input_region::on_overlay_shown(&window);
}

fn result_panel_allows(setting: &str, mode: &str) -> bool {
    match setting {
        "off" => false,
        "all" => true,
        "command_llm" => matches!(mode, "command" | "llm" | "transform"),
        _ => mode == "command",
    }
}

pub fn should_show_result_panel(app: &AppHandle, mode: &str, text: &str) -> bool {
    if !crate::audio::clean_recording::has_speech(text) {
        return false;
    }
    let s = settings::load_settings(app);
    if s.overlay_mode.as_str() == "hidden" {
        return false;
    }
    result_panel_allows(&s.result_panel_mode, mode)
}

pub fn show_result_panel(app: &AppHandle, payload: FinalResultPayload) {
    *PENDING_RESULT.lock() = Some(payload);
    let generation = RESULT_PANEL_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    present_on_main_thread(app, present_result_overlay);
    spawn_result_panel_watchdog(app, generation);
}

pub fn show_result_panel_if_allowed(
    app: &AppHandle,
    mode: &str,
    text: &str,
    prompt_name: impl FnOnce() -> Option<String>,
) {
    if !should_show_result_panel(app, mode, text) {
        return;
    }
    show_result_panel(
        app,
        FinalResultPayload {
            text: text.to_string(),
            prompt_name: prompt_name(),
            mode: mode.to_string(),
        },
    );
}

// Last resort when the webview dies or misses the event: the React timer
// owns the nominal lifetime, this only fires at 3x the configured duration.
fn spawn_result_panel_watchdog(app: &AppHandle, generation: u64) {
    let secs = settings::load_settings(app)
        .result_panel_duration_secs
        .clamp(MIN_RESULT_PANEL_SECS, MAX_RESULT_PANEL_SECS);
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(secs * 3));
        if RESULT_PANEL_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        hide_overlay_if_idle(&app_clone);
    });
}

// Honors the "always" overlay mode and keeps the window up while a session or
// a transform is in flight; otherwise tears the overlay down so it does not
// linger between flashes.
pub fn hide_overlay_if_idle(app: &AppHandle) {
    invalidate_result_panel();
    if settings::load_settings(app).overlay_mode.as_str() == "always" {
        return;
    }
    if crate::llm::is_transform_active() {
        return;
    }
    let state = app.state::<crate::audio::types::AudioState>();
    if !state.is_session_active() {
        hide_recording_overlay(app);
    }
}

// Keeps the overlay alive long enough to render "llm-error", then defers to
// hide_overlay_if_idle so a result panel or a new recording survives.
pub(crate) fn hide_overlay_after_error(app: &AppHandle) {
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(ERROR_OVERLAY_LINGER);
        if has_pending_result() {
            return;
        }
        hide_overlay_if_idle(&app_clone);
    });
}

pub(crate) fn notify_overlay_error(app: &AppHandle, event: &'static str) {
    begin_overlay_session(app);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(OVERLAY_MOUNT_DELAY);
        let _ = app.emit(event, ());
        hide_overlay_after_error(&app);
    });
}

// Leaves PENDING_RESULT untouched so the `has_pending_result` guards keep
// protecting the displayed card; only the watchdog is disarmed.
pub fn acknowledge_result_panel_shown() {
    RESULT_PANEL_GENERATION.fetch_add(1, Ordering::SeqCst);
}

pub fn take_pending_result() -> Option<FinalResultPayload> {
    RESULT_PANEL_GENERATION.fetch_add(1, Ordering::SeqCst);
    PENDING_RESULT.lock().take()
}

pub fn has_pending_result() -> bool {
    PENDING_RESULT.lock().is_some()
}

// Bumping the generation disarms the watchdog of the dismissed card, which
// would otherwise hide whatever the overlay shows at 3x the duration.
pub fn invalidate_result_panel() {
    RESULT_PANEL_GENERATION.fetch_add(1, Ordering::SeqCst);
    *PENDING_RESULT.lock() = None;
}

// Reuse the existing window on the hot path. Destroying+recreating
// per press caused a visible double-overlay flicker. React handles
// auto-hide via hide_overlay_if_idle.
pub fn flash_text_in_overlay(app: &AppHandle, text: String) {
    if let Some(window) = app.get_webview_window("recording_overlay") {
        let app_clone = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = window.emit("mode-flash", &text);
            let _ = window.show();
            let _ = window.set_always_on_top(true);
            crate::overlay::input_region::on_overlay_shown(&window);
            update_overlay_position(&app_clone);
        });
        return;
    }

    // Cold start: no window yet. Stage the payload so the webview can pick
    // it up at mount via `consume_pending_mode_flash`.
    {
        let state = app.state::<PendingFlashState>();
        *state.0.lock() = Some(text);
    }
    show_recording_overlay(app);
}

pub fn update_overlay_position(app_handle: &AppHandle) {
    ensure_overlay(app_handle);

    #[cfg(target_os = "linux")]
    {
        if GTK_LAYER_SHELL_ACTIVE.load(Ordering::Relaxed) {
            if let Some(window) = app_handle.get_webview_window("recording_overlay") {
                // Refresh anchors in case overlay_position changed since
                // window creation. Size still needs Tauri because
                // layer-shell does not size the surface.
                let win_for_main = window.clone();
                let _ = app_handle.run_on_main_thread(move || {
                    apply_gtk_layer_shell_anchors(&win_for_main);
                });
                if let Some((_, _, w, h)) = calculate_overlay_geometry(app_handle) {
                    let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                        width: w,
                        height: h,
                    }));
                }
                return;
            }
        }
    }

    if let Some((x, y, w, h)) = calculate_overlay_geometry(app_handle) {
        if let Some(window) = app_handle.get_webview_window("recording_overlay") {
            let _ =
                window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }));
            let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                width: w,
                height: h,
            }));
        }
    }
}

pub fn hide_recording_overlay(app_handle: &AppHandle) {
    if let Some(window) = app_handle.get_webview_window("recording_overlay") {
        // Windows/macOS: keep alive (hidden) so next show is instant.
        // layer-shell: hide to preserve init state across sessions.
        // X11 fallback: destroy to avoid stale GTK transparent frames.
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if let Err(e) = window.hide() {
            warn!("recording_overlay hide failed: {}", e);
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            if is_layer_shell_active() {
                if let Err(e) = window.hide() {
                    warn!("recording_overlay hide failed: {}", e);
                }
            } else {
                if let Err(e) = window.destroy() {
                    warn!("recording_overlay destroy on hide failed: {}", e);
                }
                #[cfg(target_os = "linux")]
                GTK_LAYER_SHELL_ACTIVE.store(false, Ordering::Relaxed);
            }
        }
        // Timestamp for the paste path; `.max(1)` keeps 0 reserved
        // as the "never hidden" sentinel.
        OVERLAY_LAST_HIDE_MS.store(now_unix_millis().max(1), Ordering::Relaxed);
    } else {
        debug!("recording_overlay already absent on hide_recording_overlay");
    }
    clear_pending_flash(app_handle);
}

pub fn clear_pending_flash(app_handle: &AppHandle) {
    *app_handle.state::<PendingFlashState>().0.lock() = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [&str; 4] = ["standard", "command", "llm", "transform"];

    fn allowed_modes(setting: &str) -> Vec<&'static str> {
        MODES
            .into_iter()
            .filter(|mode| result_panel_allows(setting, mode))
            .collect()
    }

    #[test]
    fn off_never_allows_the_result_panel() {
        assert!(allowed_modes("off").is_empty());
    }

    #[test]
    fn command_allows_command_only() {
        assert_eq!(allowed_modes("command"), ["command"]);
    }

    #[test]
    fn command_llm_excludes_standard_only() {
        assert_eq!(
            allowed_modes("command_llm"),
            ["command", "llm", "transform"]
        );
    }

    #[test]
    fn all_allows_every_mode() {
        assert_eq!(allowed_modes("all"), MODES);
    }

    #[test]
    fn unknown_setting_falls_back_to_command() {
        assert_eq!(allowed_modes(""), ["command"]);
        assert_eq!(allowed_modes("commands"), ["command"]);
        assert_eq!(allowed_modes("Commands"), ["command"]);
    }

    fn stage_pending_result() {
        *PENDING_RESULT.lock() = Some(FinalResultPayload {
            text: "result".to_string(),
            prompt_name: None,
            mode: "command".to_string(),
        });
    }

    // One test for the three dismissals: PENDING_RESULT and
    // RESULT_PANEL_GENERATION are process-wide, so separate cases would race.
    #[test]
    fn every_dismissal_disarms_the_watchdog_of_the_shown_card() {
        let generation = || RESULT_PANEL_GENERATION.load(Ordering::SeqCst);

        stage_pending_result();
        let armed = generation();
        acknowledge_result_panel_shown();
        assert_ne!(generation(), armed);
        assert!(has_pending_result());

        let armed = generation();
        assert!(take_pending_result().is_some());
        assert_ne!(generation(), armed);
        assert!(!has_pending_result());

        stage_pending_result();
        let armed = generation();
        invalidate_result_panel();
        assert_ne!(generation(), armed);
        assert!(!has_pending_result());
    }
}
