pub mod capture;
pub mod cli_dispatch;
pub mod helpers;
mod modifiers;
pub mod registry;
pub mod shortcuts;
pub mod types;

#[cfg(target_os = "linux")]
mod platform_linux;

#[cfg(target_os = "windows")]
mod platform_windows;

#[cfg(target_os = "macos")]
mod platform_macos;

#[cfg(target_os = "macos")]
pub mod accessibility_macos;

#[cfg(target_os = "macos")]
pub(crate) use platform_macos::command_keycode_for_char;

pub use helpers::{keys_to_string, parse_binding_keys};
pub use modifiers::wait_for_modifiers_released;
pub use registry::ShortcutRegistryState;
pub use shortcuts::{force_stop_recording, handle_shortcut_event, init_shortcuts};
pub use types::{ActivationMode, ShortcutAction, ShortcutState};
