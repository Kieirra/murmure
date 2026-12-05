use log::warn;
use tauri::{window::Color, AppHandle, Manager, Theme};

const DARK_BACKGROUND: Color = Color(24, 24, 27, 255);
const LIGHT_BACKGROUND: Color = Color(250, 250, 250, 255);

pub fn apply_main_window_theme(app: &AppHandle, theme: &str) {
    let Some(window) = app.get_webview_window("main") else {
        warn!("Main window not found, theme not applied");
        return;
    };
    let requested = match theme {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    };
    if let Err(e) = window.set_theme(requested) {
        warn!("Failed to set window theme: {}", e);
    }
    let background = match window.theme() {
        Ok(Theme::Light) => LIGHT_BACKGROUND,
        _ => DARK_BACKGROUND,
    };
    if let Err(e) = window.set_background_color(Some(background)) {
        warn!("Failed to set window background color: {}", e);
    }
}
