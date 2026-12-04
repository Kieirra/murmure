use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Manager};

use super::helpers::{migrate_legacy_paste_method, normalize_result_panel_mode};
use super::types::AppSettings;

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    if let Err(e) = fs::create_dir_all(&dir) {
        return Err(format!("create_dir_all failed: {}", e));
    }
    Ok(dir.join("settings.json"))
}

const IO_RETRY_ATTEMPTS: u32 = 3;
const IO_RETRY_DELAY: Duration = Duration::from_millis(50);

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn load_settings(app: &AppHandle) -> AppSettings {
    let path = match settings_path(app) {
        Ok(p) => p,
        Err(_) => return AppSettings::default(),
    };
    load_settings_from(&path)
}

fn load_settings_from(path: &Path) -> AppSettings {
    match read_settings_file(path) {
        Ok(content) => {
            let mut settings = parse_settings(&content);
            settings.result_panel_mode =
                normalize_result_panel_mode(&settings.result_panel_mode).to_string();
            settings
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let defaults = AppSettings::default();
            let _ = save_settings_to(path, &defaults);
            defaults
        }
        Err(e) => {
            // The file exists but cannot be read right now (locked by an
            // antivirus scan, invalid UTF-8 after an interrupted write...).
            // Keep it: writing defaults here would destroy the user's config.
            log::warn!(
                "settings.json could not be read, using defaults without overwriting it: {}",
                e
            );
            backup_unreadable_settings(path);
            AppSettings::default()
        }
    }
}

fn is_transient_read_error(err: &io::Error) -> bool {
    !matches!(
        err.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::InvalidData
    )
}

fn is_transient_rename_error(err: &io::Error) -> bool {
    #[cfg(windows)]
    let windows_lock = matches!(err.raw_os_error(), Some(5 | 32 | 33));
    #[cfg(not(windows))]
    let windows_lock = false;

    err.kind() == io::ErrorKind::PermissionDenied || windows_lock
}

/// Reads settings.json, retrying a few times so that a short lock held by
/// another process (antivirus, backup tool) does not count as a failure.
fn read_settings_file(path: &Path) -> io::Result<String> {
    let mut attempt = 1;
    loop {
        match fs::read_to_string(path) {
            Err(e) if is_transient_read_error(&e) && attempt < IO_RETRY_ATTEMPTS => {
                attempt += 1;
                thread::sleep(IO_RETRY_DELAY);
            }
            result => return result,
        }
    }
}

fn backup_unreadable_settings(path: &Path) {
    let bak = path.with_extension("json.bak");
    match fs::copy(path, &bak) {
        Ok(_) => log::warn!(
            "Kept a copy of the unreadable settings at {}",
            bak.display()
        ),
        Err(e) => log::warn!("Could not back up the unreadable settings: {}", e),
    }
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    save_settings_to(&path, settings)
}

fn save_settings_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    write_atomic(path, content.as_bytes()).map_err(|e| e.to_string())
}

fn temp_path_for(path: &Path) -> PathBuf {
    let seq = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "settings.json".into());
    name.push(format!(".{}.{}.tmp", std::process::id(), seq));
    path.with_file_name(name)
}

fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match fs::rename(from, to) {
            Err(e) if is_transient_rename_error(&e) && attempt < IO_RETRY_ATTEMPTS => {
                attempt += 1;
                thread::sleep(IO_RETRY_DELAY);
            }
            result => return result,
        }
    }
}

/// Writes to a unique temporary file next to `path`, then renames it over
/// `path`, so an interrupted or concurrent write leaves a complete file intact.
fn write_atomic(path: &Path, content: &[u8]) -> io::Result<()> {
    let tmp = temp_path_for(path);
    write_atomic_via(path, &tmp, content)
}

fn write_atomic_via(path: &Path, tmp: &Path, content: &[u8]) -> io::Result<()> {
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(tmp)?;
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        rename_with_retry(tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn remove_dictionary_from_settings(
    app: &AppHandle,
    mut settings: AppSettings,
) -> Result<AppSettings, String> {
    settings.dictionary = Vec::new();
    save_settings(app, &settings)?;
    Ok(settings)
}

fn parse_settings(content: &str) -> AppSettings {
    let mut value = match serde_json::from_str::<serde_json::Value>(content) {
        Ok(value) => value,
        Err(_) => return AppSettings::default(),
    };
    migrate_legacy_paste_method(&mut value);
    serde_json::from_value(value).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::PasteMethod;

    #[test]
    fn legacy_none_paste_method_disables_auto_insert_and_keeps_other_settings() {
        for legacy in ["none", "None"] {
            let content = format!(
                r#"{{"paste_method":"{}","copy_to_clipboard":true,"api_port":4900}}"#,
                legacy
            );

            let settings = parse_settings(&content);

            assert_eq!(settings.paste_method, PasteMethod::CtrlV);
            assert!(!settings.auto_insert);
            assert!(settings.copy_to_clipboard);
            assert_eq!(settings.api_port, 4900);
        }
    }

    fn temp_settings_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "murmure-settings-{}-{}-{:?}",
            name,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create the test settings dir");
        dir.join("settings.json")
    }

    fn custom_settings() -> AppSettings {
        AppSettings {
            wake_word_record: "écris".to_string(),
            api_port: 4900,
            ..AppSettings::default()
        }
    }

    fn leftover_temp_files(path: &Path) -> usize {
        fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .count()
    }

    #[test]
    fn missing_file_writes_defaults() {
        let path = temp_settings_path("missing");

        let settings = load_settings_from(&path);

        assert_eq!(settings.api_port, AppSettings::default().api_port);
        assert!(path.exists());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn unreadable_file_is_not_overwritten_and_is_backed_up() {
        let path = temp_settings_path("unreadable");
        let content = serde_json::to_string_pretty(&custom_settings()).unwrap();
        // An interrupted write that stops inside the two bytes of "é" leaves
        // a file that is not valid UTF-8, so read_to_string fails.
        let cut = content.find('é').unwrap() + 1;
        fs::write(&path, &content.as_bytes()[..cut]).unwrap();

        let settings = load_settings_from(&path);

        assert_eq!(settings.api_port, AppSettings::default().api_port);
        let original = &content.as_bytes()[..cut];
        assert!(
            fs::read(&path).unwrap() == original,
            "settings.json was overwritten"
        );
        assert!(
            fs::read(path.with_extension("json.bak")).unwrap() == original,
            "settings.json.bak does not hold the unreadable file"
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn save_round_trips_and_leaves_no_temp_file() {
        let path = temp_settings_path("roundtrip");
        fs::write(&path, "old content").unwrap();

        save_settings_to(&path, &custom_settings()).unwrap();
        let settings = load_settings_from(&path);

        assert_eq!(settings.wake_word_record, "écris");
        assert_eq!(settings.api_port, 4900);
        assert_eq!(leftover_temp_files(&path), 0);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn failed_save_keeps_the_previous_file() {
        let path = temp_settings_path("failedsave");
        let previous = serde_json::to_string_pretty(&custom_settings()).unwrap();
        fs::write(&path, &previous).unwrap();
        let blocked_tmp = path.with_extension("json.tmp");
        fs::create_dir(&blocked_tmp).unwrap();

        let result = write_atomic_via(&path, &blocked_tmp, b"{}");

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), previous);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn failed_rename_removes_temp_file() {
        let path = temp_settings_path("failedrename");
        // A non-empty directory at the target makes fs::rename fail on all OSes.
        fs::create_dir(&path).unwrap();
        fs::write(path.join("blocker"), b"x").unwrap();

        let result = save_settings_to(&path, &custom_settings());

        assert!(result.is_err());
        assert_eq!(leftover_temp_files(&path), 0);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn concurrent_saves_never_corrupt_or_error() {
        let path = temp_settings_path("concurrent");
        let a = custom_settings();
        let b = AppSettings::default();
        save_settings_to(&path, &a).unwrap();

        let handles: Vec<_> = (0..4)
            .map(|i| {
                let p = path.clone();
                let s = if i % 2 == 0 { a.clone() } else { b.clone() };
                thread::spawn(move || {
                    for _ in 0..25 {
                        save_settings_to(&p, &s).unwrap();
                    }
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }

        let final_content = fs::read_to_string(&path).unwrap();
        assert!(serde_json::from_str::<AppSettings>(&final_content).is_ok());
        assert_eq!(leftover_temp_files(&path), 0);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn transient_read_error_recovers_on_retry() {
        use std::os::unix::fs::PermissionsExt;

        let path = temp_settings_path("retry");
        save_settings_to(&path, &custom_settings()).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();

        let unlock_path = path.clone();
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            fs::set_permissions(&unlock_path, fs::Permissions::from_mode(0o644)).unwrap();
        });

        let loaded = load_settings_from(&path);
        handle.join().unwrap();

        assert_eq!(loaded.api_port, 4900);
        assert!(!path.with_extension("json.bak").exists());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn missing_auto_insert_defaults_to_true() {
        let settings = parse_settings(r#"{"paste_method":"direct"}"#);

        assert_eq!(settings.paste_method, PasteMethod::Direct);
        assert!(settings.auto_insert);
    }
}
