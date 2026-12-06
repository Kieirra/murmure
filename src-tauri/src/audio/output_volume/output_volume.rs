use super::platform;
use super::LoweredState;
use log::{debug, trace};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub fn unsupported_reason() -> Option<String> {
    platform::unsupported_reason()
}

pub fn lower_and_persist(app: &AppHandle, percent: u8) -> Option<LoweredState> {
    let leftovers = read_marker(app).and_then(|pending| platform::restore(&pending));
    let lowered = platform::lower(percent);
    let pending = match &lowered {
        Some(state) => {
            debug!("Lowered output volume");
            trace!("Lowered output volume: {:?}", state);
            Some(platform::merge_pending(state, leftovers))
        }
        None => {
            debug!("Output volume not lowered, recording continues at full volume");
            leftovers
        }
    };
    save_marker(app, pending.as_ref());
    lowered
}

pub fn restore_and_save_pending(app: &AppHandle, state: &LoweredState) {
    let pending = platform::merge_pending(state, read_marker(app));
    save_marker(app, platform::restore(&pending).as_ref());
}

pub fn restore_pending(app: &AppHandle) {
    let Some(pending) = read_marker(app) else {
        return;
    };
    debug!("Restoring output volume left over by a previous run");
    save_marker(app, platform::restore(&pending).as_ref());
}

fn marker_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    if let Err(e) = fs::create_dir_all(&dir) {
        return Err(format!("create_dir_all failed: {}", e));
    }
    Ok(dir.join("output-volume-restore.json"))
}

fn read_marker(app: &AppHandle) -> Option<LoweredState> {
    let path = marker_path(app).ok()?;
    let content = fs::read_to_string(&path).ok()?;
    match serde_json::from_str::<LoweredState>(&content) {
        Ok(state) => Some(state),
        Err(e) => {
            debug!("Discarding unreadable output volume marker: {}", e);
            let _ = fs::remove_file(&path);
            None
        }
    }
}

fn save_marker(app: &AppHandle, pending: Option<&LoweredState>) {
    match pending {
        Some(state) => {
            if let Err(e) = persist(app, state) {
                debug!("Failed to persist output volume marker: {}", e);
            }
        }
        None => clear(app),
    }
}

fn persist(app: &AppHandle, state: &LoweredState) -> Result<(), String> {
    let path = marker_path(app)?;
    let content = serde_json::to_string(state).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())
}

fn clear(app: &AppHandle) {
    if let Ok(path) = marker_path(app) {
        let _ = fs::remove_file(path);
    }
}
