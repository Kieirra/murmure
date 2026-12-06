use super::helpers::{levels_match, lowered_levels, now_unix_secs};
use super::types::LoweredOutput;
use core_foundation::base::TCFType;
use core_foundation::string::{CFString, CFStringRef};
use log::debug;
use std::ffi::c_void;
use std::mem::size_of;

const TOLERANCE: u32 = 250;
const SCALE: f32 = 10000.0;
const OSASCRIPT_STEP: u32 = 100;
const OSASCRIPT_MAX_LEVEL: u32 = 100;

const SYSTEM_OBJECT: u32 = 1;
const MAIN_ELEMENT: u32 = 0;
const SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const SCOPE_OUTPUT: u32 = u32::from_be_bytes(*b"outp");

const DEFAULT_OUTPUT_DEVICE: PropertyAddress = PropertyAddress {
    selector: u32::from_be_bytes(*b"dOut"),
    scope: SCOPE_GLOBAL,
    element: MAIN_ELEMENT,
};
const DEVICES: PropertyAddress = PropertyAddress {
    selector: u32::from_be_bytes(*b"dev#"),
    scope: SCOPE_GLOBAL,
    element: MAIN_ELEMENT,
};
const DEVICE_UID: PropertyAddress = PropertyAddress {
    selector: u32::from_be_bytes(*b"uid "),
    scope: SCOPE_GLOBAL,
    element: MAIN_ELEMENT,
};
const MAIN_VOLUME: PropertyAddress = PropertyAddress {
    selector: u32::from_be_bytes(*b"vmvc"),
    scope: SCOPE_OUTPUT,
    element: MAIN_ELEMENT,
};

#[repr(C)]
struct PropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectHasProperty(object: u32, address: *const PropertyAddress) -> u8;
    fn AudioObjectGetPropertyDataSize(
        object: u32,
        address: *const PropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
    ) -> i32;
    fn AudioObjectGetPropertyData(
        object: u32,
        address: *const PropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
        object: u32,
        address: *const PropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: u32,
        data: *const c_void,
    ) -> i32;
}

pub fn unsupported_reason() -> Option<String> {
    let level = default_output_device()
        .and_then(read_main_volume)
        .or_else(osascript_level);
    level.is_none().then(|| "no_volume_control".to_string())
}

pub fn lower(percent: u8) -> Option<LoweredOutput> {
    lower_with_core_audio(percent).or_else(|| {
        debug!("CoreAudio output volume unavailable, falling back to osascript");
        lower_with_osascript(percent)
    })
}

pub fn restore(state: &LoweredOutput) -> Option<LoweredOutput> {
    if state.target.is_empty() {
        restore_level(state, osascript_level, set_osascript_level);
    } else if let Some(device) = device_with_uid(&state.target) {
        restore_level(
            state,
            || read_main_volume(device),
            |level| write_main_volume(device, level),
        );
    } else {
        debug!("Lowered output device is gone, nothing to restore");
    }
    None
}

pub fn merge_pending(newer: &LoweredOutput, _older: Option<LoweredOutput>) -> LoweredOutput {
    newer.clone()
}

fn lower_with_core_audio(percent: u8) -> Option<LoweredOutput> {
    let device = default_output_device()?;
    if unsafe { AudioObjectHasProperty(device, &MAIN_VOLUME) } == 0 {
        return None;
    }
    let target = device_uid(device)?;
    let original = vec![read_main_volume(device)?];
    let applied = lowered_levels(&original, percent);
    write_main_volume(device, *applied.first()?)?;
    Some(LoweredOutput {
        target,
        original,
        applied,
        application: None,
        lowered_at: now_unix_secs(),
    })
}

fn lower_with_osascript(percent: u8) -> Option<LoweredOutput> {
    let original = vec![osascript_level()?];
    let applied = lowered_levels(&original, percent);
    set_osascript_level(*applied.first()?)?;
    Some(LoweredOutput {
        target: String::new(),
        original,
        applied,
        application: None,
        lowered_at: now_unix_secs(),
    })
}

fn restore_level(
    state: &LoweredOutput,
    read: impl FnOnce() -> Option<u32>,
    write: impl FnOnce(u32) -> Option<()>,
) {
    let Some(current) = read() else {
        return;
    };
    if !levels_match(&[current], &state.applied, TOLERANCE) {
        debug!("Output volume changed since it was lowered, keeping the user value");
        return;
    }
    match state.original.first() {
        Some(level) => {
            if write(*level).is_none() {
                debug!("Failed to restore output volume");
            }
        }
        None => debug!("No output volume to restore"),
    }
}

fn default_output_device() -> Option<u32> {
    let mut device: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            SYSTEM_OBJECT,
            &DEFAULT_OUTPUT_DEVICE,
            0,
            std::ptr::null(),
            &mut size,
            (&mut device as *mut u32).cast(),
        )
    };
    (status == 0 && device != 0).then_some(device)
}

fn device_with_uid(uid: &str) -> Option<u32> {
    let mut size: u32 = 0;
    let status = unsafe {
        AudioObjectGetPropertyDataSize(SYSTEM_OBJECT, &DEVICES, 0, std::ptr::null(), &mut size)
    };
    if status != 0 {
        return None;
    }
    let mut devices = vec![0u32; size as usize / size_of::<u32>()];
    let mut size = (devices.len() * size_of::<u32>()) as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            SYSTEM_OBJECT,
            &DEVICES,
            0,
            std::ptr::null(),
            &mut size,
            devices.as_mut_ptr().cast(),
        )
    };
    if status != 0 {
        return None;
    }
    devices.truncate(size as usize / size_of::<u32>());
    devices
        .into_iter()
        .find(|device| device_uid(*device).as_deref() == Some(uid))
}

fn device_uid(device: u32) -> Option<String> {
    let mut uid: CFStringRef = std::ptr::null();
    let mut size = size_of::<CFStringRef>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            device,
            &DEVICE_UID,
            0,
            std::ptr::null(),
            &mut size,
            (&mut uid as *mut CFStringRef).cast(),
        )
    };
    if status != 0 || uid.is_null() {
        return None;
    }
    let uid = unsafe { CFString::wrap_under_create_rule(uid) };
    Some(uid.to_string())
}

fn read_main_volume(device: u32) -> Option<u32> {
    let mut volume: f32 = 0.0;
    let mut size = size_of::<f32>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            device,
            &MAIN_VOLUME,
            0,
            std::ptr::null(),
            &mut size,
            (&mut volume as *mut f32).cast(),
        )
    };
    (status == 0).then(|| (volume * SCALE).round() as u32)
}

fn write_main_volume(device: u32, level: u32) -> Option<()> {
    let volume = (level as f32 / SCALE).min(1.0);
    let status = unsafe {
        AudioObjectSetPropertyData(
            device,
            &MAIN_VOLUME,
            0,
            std::ptr::null(),
            size_of::<f32>() as u32,
            (&volume as *const f32).cast(),
        )
    };
    match status {
        0 => Some(()),
        _ => {
            debug!("CoreAudio set volume failed with status {}", status);
            None
        }
    }
}

fn osascript_level() -> Option<u32> {
    let output = std::process::Command::new("osascript")
        .args(["-e", "output volume of (get volume settings)"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let level: u32 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    Some(level * OSASCRIPT_STEP)
}

fn set_osascript_level(level: u32) -> Option<()> {
    let script = format!(
        "set volume output volume {}",
        (level / OSASCRIPT_STEP).min(OSASCRIPT_MAX_LEVEL)
    );
    let output = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .ok()?;

    match output.status.success() {
        true => Some(()),
        false => {
            debug!(
                "osascript set volume failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            None
        }
    }
}
