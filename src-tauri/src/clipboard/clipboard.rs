use super::snapshot::ClipboardSnapshot;
use super::types::PasteOutcome;
use crate::settings;
use crate::settings::PasteMethod;
use enigo::{Key, Keyboard};
use log::{debug, warn};
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;
use tauri::Manager;
use tauri_plugin_clipboard_manager::ClipboardExt;

pub fn paste(text: &str, app_handle: &tauri::AppHandle) -> Result<PasteOutcome, String> {
    let app_settings = settings::load_settings(app_handle);
    if !app_settings.auto_insert {
        if app_settings.copy_to_clipboard {
            write_clipboard(text, app_handle)?;
        }
        return Ok(PasteOutcome::Pasted);
    }
    paste_with_delay(text, app_handle, &app_settings, 100)
}

pub fn paste_last_transcript(
    text: &str,
    app_handle: &tauri::AppHandle,
) -> Result<PasteOutcome, String> {
    let app_settings = settings::load_settings(app_handle);
    paste_with_delay(text, app_handle, &app_settings, 400)
}

pub fn copy_to_clipboard(text: &str, app_handle: &tauri::AppHandle) -> Result<(), String> {
    write_clipboard(text, app_handle)
}

#[allow(unused_variables)]
fn paste_with_delay(
    text: &str,
    app_handle: &tauri::AppHandle,
    app_settings: &settings::AppSettings,
    macos_delay_ms: u64,
) -> Result<PasteOutcome, String> {
    if crate::utils::platform::foreground_window_is_elevated() {
        write_clipboard(text, app_handle)?;
        warn!("Foreground window runs as administrator, the text was left in the clipboard");
        return Ok(PasteOutcome::Blocked);
    }

    if app_settings.paste_method == PasteMethod::Direct {
        return paste_direct(text, app_handle).map(|()| PasteOutcome::Pasted);
    }

    let snapshot = ClipboardSnapshot::capture(app_handle);

    write_clipboard(text, app_handle)?;

    #[cfg(target_os = "linux")]
    {
        let sleep_ms = if crate::utils::platform::is_wayland_session() {
            wayland_post_clipboard_delay_ms()
        } else {
            150
        };
        std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
    }
    #[cfg(target_os = "macos")]
    std::thread::sleep(std::time::Duration::from_millis(macos_delay_ms));
    #[cfg(target_os = "windows")]
    std::thread::sleep(std::time::Duration::from_millis(50));

    log::debug!(
        "paste_with_delay calling send_paste, method={:?}, text_len={}",
        app_settings.paste_method,
        text.len()
    );
    let shortcut_state = app_handle.state::<crate::shortcuts::types::ShortcutState>();
    shortcut_state.set_suspended(true);
    let paste_result = send_paste(&app_settings.paste_method, app_handle);
    log::debug!("paste_with_delay send_paste returned Ok");

    #[cfg(target_os = "linux")]
    std::thread::sleep(std::time::Duration::from_millis(200));
    #[cfg(target_os = "macos")]
    std::thread::sleep(std::time::Duration::from_millis(200));
    #[cfg(target_os = "windows")]
    std::thread::sleep(std::time::Duration::from_millis(100));

    shortcut_state.set_suspended(false);
    paste_result?;

    if !app_settings.copy_to_clipboard {
        snapshot
            .restore(app_handle)
            .map_err(|e| format!("Failed to restore clipboard: {}", e))?;
    }
    Ok(PasteOutcome::Pasted)
}

pub(crate) fn write_clipboard(text: &str, app_handle: &tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            if is_wl_copy_available() {
                match wl_copy_bytes(text.as_bytes(), None) {
                    Ok(()) => {
                        debug!("Clipboard written via wl-copy ({} bytes)", text.len());
                        return Ok(());
                    }
                    Err(e) => {
                        warn!("wl-copy failed: {}, falling back to Tauri clipboard", e);
                    }
                }
            } else {
                warn_wl_copy_missing_once();
            }
        }
    }

    app_handle
        .clipboard()
        .write_text(text)
        .map_err(|e| format!("Failed to write to clipboard: {}", e))
}

#[cfg(target_os = "linux")]
fn is_wl_copy_available() -> bool {
    static CACHE: OnceLock<bool> = OnceLock::new();
    *CACHE.get_or_init(|| {
        Command::new("which")
            .arg("wl-copy")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    })
}

#[cfg(target_os = "linux")]
pub(crate) fn is_wl_paste_available() -> bool {
    static CACHE: OnceLock<bool> = OnceLock::new();
    *CACHE.get_or_init(|| {
        Command::new("which")
            .arg("wl-paste")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    })
}

#[cfg(target_os = "linux")]
fn warn_wl_copy_missing_once() {
    static LOGGED: OnceLock<()> = OnceLock::new();
    LOGGED.get_or_init(|| {
        warn!(
            "wl-copy not found, falling back to Tauri clipboard (paste may fail under Wayland; \
             install the `wl-clipboard` package to fix it)"
        );
    });
}

// stdin (not argv) keeps the payload off ARG_MAX limits and out of `ps`.
// Stdio::null on stdout/stderr is required: wl-copy forks a persistent
// daemon that inherits the parent fds; piping them blocks wait() forever.
#[cfg(target_os = "linux")]
pub(crate) fn wl_copy_bytes(payload: &[u8], mime: Option<&str>) -> Result<(), String> {
    use std::io::Write;

    let mut command = Command::new("wl-copy");
    if let Some(mime) = mime {
        command.arg("-t").arg(mime);
    }

    let mut child = command
        .arg("--")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn wl-copy: {}", e))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "wl-copy stdin unavailable".to_string())?;
        stdin
            .write_all(payload)
            .map_err(|e| format!("Failed to write to wl-copy stdin: {}", e))?;
    }

    let status = child
        .wait()
        .map_err(|e| format!("Failed to wait for wl-copy: {}", e))?;

    if !status.success() {
        return Err(format!("wl-copy exited with status {:?}", status.code()));
    }

    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn wl_paste_types() -> Result<Vec<String>, String> {
    let output = Command::new("wl-paste")
        .arg("--list-types")
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to spawn wl-paste: {}", e))?;

    if !output.status.success() {
        debug!("wl-paste --list-types returned no selection");
        return Ok(Vec::new());
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

#[cfg(target_os = "linux")]
pub(crate) fn wl_paste_bytes(mime: &str) -> Result<Vec<u8>, String> {
    let output = Command::new("wl-paste")
        .arg("--no-newline")
        .arg("-t")
        .arg(mime)
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to spawn wl-paste: {}", e))?;

    match output.status.success() {
        true => Ok(output.stdout),
        false => Err(format!("exited with status {:?}", output.status.code())),
    }
}

#[cfg(target_os = "macos")]
const MACOS_TEXT_CHUNK_CHARS: usize = 20;
#[cfg(target_os = "macos")]
const MACOS_TEXT_CHUNK_PAUSE: std::time::Duration = std::time::Duration::from_millis(20);

#[allow(unused_variables)]
fn paste_direct(text: &str, app_handle: &tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            return paste_direct_wayland(text);
        }
    }

    log::debug!("paste_direct: enigo path (len={})", text.len());
    crate::utils::enigo_session::with_enigo(app_handle, |enigo| type_text(enigo, text))
}

#[cfg(not(target_os = "macos"))]
fn type_text(enigo: &mut enigo::Enigo, text: &str) -> Result<(), String> {
    enigo
        .text(text)
        .map_err(|e| format!("Failed to type text: {}", e))
}

#[cfg(target_os = "macos")]
fn type_text(enigo: &mut enigo::Enigo, text: &str) -> Result<(), String> {
    for (index, chunk) in split_into_chunks(text, MACOS_TEXT_CHUNK_CHARS)
        .into_iter()
        .enumerate()
    {
        if index > 0 {
            std::thread::sleep(MACOS_TEXT_CHUNK_PAUSE);
        }
        enigo
            .text(chunk)
            .map_err(|e| format!("Failed to type text: {}", e))?;
    }
    Ok(())
}

#[cfg(any(target_os = "macos", test))]
fn split_into_chunks(text: &str, max_chars: usize) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    for (count, (index, _)) in text.char_indices().enumerate() {
        if count > 0 && count % max_chars == 0 {
            chunks.push(&text[start..index]);
            start = index;
        }
    }
    if start < text.len() {
        chunks.push(&text[start..]);
    }
    chunks
}

// Resolve against the active layout first, so accented text is typed
// natively and only truly unreachable chars are folded or dropped.
// Direct mode never touches the clipboard: a device or keycode failure
// is propagated, never compensated by a paste.
#[cfg(target_os = "linux")]
fn paste_direct_wayland(text: &str) -> Result<(), String> {
    let resolved = crate::utils::wayland_xkb::resolve_for_typing(text);
    log::debug!(
        "paste_direct: wayland type_text path (len={})",
        resolved.len()
    );

    crate::utils::wayland_inject::type_text(&resolved).map_err(|e| e.to_string())
}

// 150 ms lets the Wayland clipboard write propagate. Add 400 ms after a
// recent overlay destroy so KWin restores keyboard focus before Ctrl+V
// fires; otherwise synthetic keys land in the void.
#[cfg(target_os = "linux")]
fn wayland_post_clipboard_delay_ms() -> u64 {
    let mut sleep_ms: u64 = 150;
    if crate::overlay::overlay::millis_since_last_overlay_hide() < 2000 {
        sleep_ms += 400;
    }
    sleep_ms
}

#[allow(unused_variables)]
fn send_paste(paste_method: &PasteMethod, app_handle: &tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            let shift = *paste_method == PasteMethod::CtrlShiftV;
            log::debug!(
                "send_paste: Wayland path (uinput Ctrl+{}V)",
                if shift { "Shift+" } else { "" }
            );
            return crate::utils::wayland_inject::paste(shift);
        }
    }

    log::debug!("send_paste: enigo path ({:?})", paste_method);

    #[cfg(target_os = "macos")]
    let (modifier_key, key_code) = (Key::Meta, command_key(app_handle, 'v', ANSI_V_KEYCODE));
    #[cfg(target_os = "windows")]
    let (modifier_key, key_code) = (Key::Control, Key::Other(0x56));
    #[cfg(target_os = "linux")]
    let (modifier_key, key_code) = (Key::Control, Key::Unicode('v'));

    crate::utils::enigo_session::with_enigo(app_handle, |enigo| {
        enigo
            .key(modifier_key, enigo::Direction::Press)
            .map_err(|e| format!("Failed to press modifier key: {}", e))?;

        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if *paste_method == PasteMethod::CtrlShiftV {
            enigo
                .key(Key::Shift, enigo::Direction::Press)
                .map_err(|e| format!("Failed to press Shift key: {}", e))?;
        }

        enigo
            .key(key_code, enigo::Direction::Press)
            .map_err(|e| format!("Failed to press V key: {}", e))?;

        std::thread::sleep(std::time::Duration::from_millis(50));

        enigo
            .key(key_code, enigo::Direction::Release)
            .map_err(|e| format!("Failed to release V key: {}", e))?;

        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if *paste_method == PasteMethod::CtrlShiftV {
            enigo
                .key(Key::Shift, enigo::Direction::Release)
                .map_err(|e| format!("Failed to release Shift key: {}", e))?;
        }

        enigo
            .key(modifier_key, enigo::Direction::Release)
            .map_err(|e| format!("Failed to release modifier key: {}", e))?;

        Ok(())
    })
}

#[cfg(target_os = "macos")]
const ANSI_V_KEYCODE: u16 = 9;
#[cfg(target_os = "macos")]
const ANSI_C_KEYCODE: u16 = 8;
#[cfg(target_os = "macos")]
const KEYCODE_RESOLVE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(200);

#[cfg(target_os = "macos")]
fn command_key(app_handle: &tauri::AppHandle, target: char, ansi_keycode: u16) -> Key {
    match resolve_command_keycode(app_handle, target) {
        Ok(keycode) => {
            debug!("Cmd+{} resolved to keycode {}", target, keycode);
            Key::Other(u32::from(keycode))
        }
        Err(e) => {
            warn!(
                "Could not resolve Cmd+{} for the active keyboard layout ({}), using ANSI keycode {}",
                target, e, ansi_keycode
            );
            Key::Other(u32::from(ansi_keycode))
        }
    }
}

#[cfg(target_os = "macos")]
fn resolve_command_keycode(app_handle: &tauri::AppHandle, target: char) -> Result<u16, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app_handle
        .run_on_main_thread(move || {
            let _ = tx.send(crate::shortcuts::command_keycode_for_char(target));
        })
        .map_err(|e| format!("main thread unavailable: {}", e))?;
    rx.recv_timeout(KEYCODE_RESOLVE_TIMEOUT)
        .map_err(|e| format!("no answer from the main thread: {}", e))?
        .ok_or_else(|| "no key produces it".to_string())
}

pub fn get_selected_text(app_handle: &tauri::AppHandle) -> Result<String, String> {
    let clipboard = app_handle.clipboard();
    let snapshot = ClipboardSnapshot::capture(app_handle);

    // Clear first: without this, an unchanged clipboard after Ctrl+C is
    // indistinguishable from "nothing was selected".
    clipboard
        .write_text("")
        .map_err(|e| format!("Failed to clear clipboard: {}", e))?;

    send_copy(app_handle)?;
    std::thread::sleep(std::time::Duration::from_millis(200));

    let selected_text = clipboard.read_text().unwrap_or_default();
    debug!("Selected text length: {}", selected_text.len());

    snapshot
        .restore(app_handle)
        .map_err(|e| format!("Failed to restore clipboard in get_selected_text: {}", e))?;
    debug!("Restored original clipboard content");

    if !selected_text.is_empty() {
        Ok(selected_text)
    } else {
        // Inject failures are signalled separately via the
        // `wayland-inject-unavailable` event, so an empty clipboard
        // here means the user had no selection.
        debug!("No text was selected");
        Ok(String::new())
    }
}

#[allow(unused_variables)]
fn send_copy(app_handle: &tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if crate::utils::platform::is_wayland_session() {
            log::debug!("send_copy: Wayland path (uinput Ctrl+C)");
            return crate::utils::wayland_inject::copy();
        }
    }

    log::debug!("send_copy: enigo path");

    #[cfg(target_os = "macos")]
    let (modifier_key, key_code) = (Key::Meta, command_key(app_handle, 'c', ANSI_C_KEYCODE));
    #[cfg(target_os = "windows")]
    let (modifier_key, key_code) = (Key::Control, Key::Other(0x43)); // 0x43 is C
    #[cfg(target_os = "linux")]
    let (modifier_key, key_code) = (Key::Control, Key::Unicode('c'));

    crate::utils::enigo_session::with_enigo(app_handle, |enigo| {
        enigo
            .key(modifier_key, enigo::Direction::Press)
            .map_err(|e| format!("Failed to press modifier key: {}", e))?;

        enigo
            .key(key_code, enigo::Direction::Press)
            .map_err(|e| format!("Failed to press C key: {}", e))?;

        std::thread::sleep(std::time::Duration::from_millis(50));

        enigo
            .key(key_code, enigo::Direction::Release)
            .map_err(|e| format!("Failed to release C key: {}", e))?;

        enigo
            .key(modifier_key, enigo::Direction::Release)
            .map_err(|e| format!("Failed to release modifier key: {}", e))?;

        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::split_into_chunks;

    #[test]
    fn should_keep_order_and_accents_when_text_spans_several_chunks() {
        let text = "C'est peut-être même en tant qu'adhérent que j'utilise le plus Apiglio. ";

        let chunks = split_into_chunks(text, 20);

        assert_eq!(
            chunks,
            vec![
                "C'est peut-être même",
                " en tant qu'adhérent",
                " que j'utilise le pl",
                "us Apiglio. ",
            ]
        );
    }

    #[test]
    fn should_return_a_single_chunk_when_text_fits_in_one_chunk() {
        let text = "Bonjour";

        let chunks = split_into_chunks(text, 20);

        assert_eq!(chunks, vec!["Bonjour"]);
    }

    #[test]
    fn should_not_add_an_empty_chunk_when_length_is_a_multiple_of_chunk_size() {
        let chunk = "a".repeat(20);
        let text = chunk.repeat(2);

        let chunks = split_into_chunks(&text, 20);

        assert_eq!(chunks, vec![chunk.as_str(), chunk.as_str()]);
    }
}
