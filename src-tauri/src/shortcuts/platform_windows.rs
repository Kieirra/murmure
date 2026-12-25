use log::debug;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use crate::shortcuts::registry::ShortcutRegistryState;
use crate::shortcuts::types::{KeyEventType, ShortcutState};

const RELEASE_WATCH_MODIFIER_KEYS: &[i32] = &[0x11, 0x10, 0x12, 0x5B, 0x5C];

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) }) < 0
}

pub(crate) fn any_modifier_held() -> bool {
    RELEASE_WATCH_MODIFIER_KEYS.iter().copied().any(key_down)
}

fn has_extra_modifier(keys: &[i32], down: impl Fn(i32) -> bool) -> bool {
    // A generic binding accepts either side. For a specific binding, the
    // opposite side is still an extra modifier, but the generic VK is not.
    const MODIFIERS: [(i32, [i32; 2]); 3] = [
        (0x10, [0xA0, 0xA1]), // Shift
        (0x11, [0xA2, 0xA3]), // Ctrl
        (0x12, [0xA4, 0xA5]), // Alt
    ];
    MODIFIERS.iter().any(|(generic, sides)| {
        !keys.contains(generic) && sides.iter().any(|side| !keys.contains(side) && down(*side))
    }) || (!keys.contains(&0x5B) && down(0x5B))
}

fn scan_pressed_vks(down: impl Fn(i32) -> bool) -> HashSet<i32> {
    // Windows also reports Shift, Ctrl and Alt under a second, generic VK.
    // Only capture the physical keys, including both Ctrl and Alt for AltGr.
    (0x01..=0xFE)
        .filter(|&vk| !matches!(vk, 0x10..=0x12) && down(vk))
        .collect()
}

pub fn init(app: AppHandle) {
    std::thread::spawn(move || {
        app.state::<ShortcutState>().set_capture_available(true);
        debug!("Starting Windows keyboard polling");

        let mut active_bindings: HashSet<usize> = HashSet::new();
        let mut last_press_times: Vec<Instant> = Vec::new();
        let mut previous_pressed: HashSet<i32> = HashSet::new();
        let mut was_capturing = false;

        loop {
            let shortcut_state = app.state::<ShortcutState>();
            if shortcut_state.is_capturing() {
                if !was_capturing {
                    previous_pressed = scan_pressed_vks(key_down);
                    was_capturing = true;
                }

                let pressed = scan_pressed_vks(key_down);
                for &vk in pressed.difference(&previous_pressed) {
                    crate::shortcuts::capture::handle_capture_key(&app, vk);
                }
                previous_pressed = pressed;
                std::thread::sleep(Duration::from_millis(32));
                continue;
            }
            was_capturing = false;

            if shortcut_state.is_suspended() {
                std::thread::sleep(Duration::from_millis(32));
                continue;
            }

            let registry_state = app.state::<ShortcutRegistryState>();
            let registry = registry_state.0.read();

            while last_press_times.len() < registry.bindings.len() {
                last_press_times.push(Instant::now() - Duration::from_secs(1));
            }

            for (i, binding) in registry.bindings.iter().enumerate() {
                if binding.keys.is_empty() {
                    continue;
                }

                let all_pressed = binding.keys.iter().copied().all(key_down);
                if all_pressed
                    && !active_bindings.contains(&i)
                    && !has_extra_modifier(&binding.keys, key_down)
                {
                    // Debounce for auto-repeat
                    if last_press_times[i].elapsed() < Duration::from_millis(150) {
                        continue;
                    }

                    debug!("Shortcut Pressed: {:?}", binding.action);
                    last_press_times[i] = Instant::now();
                    active_bindings.insert(i);

                    let action = binding.action.clone();
                    let mode = binding.activation_mode.clone();
                    drop(registry);

                    crate::shortcuts::handle_shortcut_event(
                        &app,
                        &action,
                        &mode,
                        KeyEventType::Pressed,
                    );
                    break;
                } else if !all_pressed && active_bindings.contains(&i) {
                    debug!("Shortcut Released: {:?}", binding.action);
                    active_bindings.remove(&i);

                    let action = binding.action.clone();
                    let mode = binding.activation_mode.clone();
                    drop(registry);

                    crate::shortcuts::handle_shortcut_event(
                        &app,
                        &action,
                        &mode,
                        KeyEventType::Released,
                    );
                    break;
                }
            }

            std::thread::sleep(Duration::from_millis(32));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::parse_binding_keys;

    fn matches(binding: &str, held: &[i32]) -> bool {
        let keys = parse_binding_keys(binding);
        !keys.is_empty()
            && keys.iter().all(|key| held.contains(key))
            && !has_extra_modifier(&keys, |vk| held.contains(&vk))
    }

    #[test]
    fn records_only_the_pressed_side_and_accepts_legacy_bindings() {
        for (generic, left, right, name) in [
            (0x10, 0xA0, 0xA1, "shift"),
            (0x11, 0xA2, 0xA3, "ctrl"),
            (0x12, 0xA4, 0xA5, "alt"),
        ] {
            for (side, key, other) in [("l", left, right), ("r", right, left)] {
                let held = [generic, key];
                assert_eq!(
                    scan_pressed_vks(|vk| held.contains(&vk)),
                    HashSet::from([key])
                );
                let binding = format!("{side}{name}");
                assert!(matches(&binding, &held));
                assert!(matches(name, &held));
                assert!(!matches(&binding, &[generic, other]));
                assert!(!matches(&binding, &[generic, key, other]));
            }
        }
    }

    #[test]
    fn right_alt_does_not_match_left_alt_tab_or_ignore_other_modifiers() {
        assert!(!matches("ralt", &[0x12, 0xA4, 0x09]));
        assert!(matches("ralt+x", &[0x12, 0xA5, 0x58]));
        assert!(!matches("ralt+x", &[0x12, 0xA5, 0x58, 0x10, 0xA0]));
        let alt_gr = [0x11, 0xA2, 0x12, 0xA5];
        assert_eq!(
            scan_pressed_vks(|vk| alt_gr.contains(&vk)),
            HashSet::from([0xA2, 0xA5])
        );
        assert!(matches("lctrl+ralt", &alt_gr));
        assert!(matches("ctrl+alt", &alt_gr));
        assert!(!matches("ralt", &alt_gr));
    }
}
