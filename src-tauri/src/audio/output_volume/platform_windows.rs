use super::helpers::{levels_match, lowered_levels, now_unix_secs};
use super::types::LoweredOutput;
use log::debug;
use windows::core::{Error as ComError, Result as ComResult, HSTRING};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

const TOLERANCE: u32 = 250;
const SCALE: f32 = 10000.0;

pub fn unsupported_reason() -> Option<String> {
    let level = with_com(|| {
        let device = default_device(&device_enumerator()?)?;
        read_level(&endpoint_volume(&device)?)
    });
    match level {
        Some(_) => None,
        None => Some("no_volume_control".to_string()),
    }
}

pub fn lower(percent: u8) -> Option<LoweredOutput> {
    with_com(|| {
        let device = default_device(&device_enumerator()?)?;
        let target = device_id(&device)?;
        let volume = endpoint_volume(&device)?;
        let original = vec![read_level(&volume)?];
        let applied = lowered_levels(&original, percent);
        let level = applied.first().copied().ok_or_else(ComError::empty)?;
        write_level(&volume, level)?;
        Ok(LoweredOutput {
            target,
            original,
            applied,
            application: None,
            lowered_at: now_unix_secs(),
        })
    })
}

pub fn restore(state: &LoweredOutput) -> Option<LoweredOutput> {
    with_com(|| {
        let enumerator = device_enumerator()?;
        let device = if state.target.is_empty() {
            default_device(&enumerator)?
        } else {
            unsafe { enumerator.GetDevice(&HSTRING::from(state.target.as_str())) }?
        };
        restore_level(&endpoint_volume(&device)?, state)
    });
    None
}

pub fn merge_pending(newer: &LoweredOutput, _older: Option<LoweredOutput>) -> LoweredOutput {
    newer.clone()
}

fn restore_level(volume: &IAudioEndpointVolume, state: &LoweredOutput) -> ComResult<()> {
    let current = read_level(volume)?;
    if !levels_match(&[current], &state.applied, TOLERANCE) {
        debug!("Output volume changed since it was lowered, keeping the user value");
        return Ok(());
    }
    match state.original.first() {
        Some(level) => write_level(volume, *level),
        None => {
            debug!("No output volume to restore");
            Ok(())
        }
    }
}

fn with_com<T>(action: impl FnOnce() -> ComResult<T>) -> Option<T> {
    let owns_com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let result = action();
    if owns_com {
        unsafe { CoUninitialize() };
    }

    match result {
        Ok(value) => Some(value),
        Err(e) => {
            debug!("Output volume COM call failed: {}", e);
            None
        }
    }
}

fn device_enumerator() -> ComResult<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn default_device(enumerator: &IMMDeviceEnumerator) -> ComResult<IMMDevice> {
    unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }
}

fn device_id(device: &IMMDevice) -> ComResult<String> {
    let id = unsafe { device.GetId() }?;
    let text = unsafe { id.to_string() };
    unsafe { CoTaskMemFree(Some(id.0 as *const _)) };
    text.map_err(ComError::from)
}

fn endpoint_volume(device: &IMMDevice) -> ComResult<IAudioEndpointVolume> {
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

fn read_level(volume: &IAudioEndpointVolume) -> ComResult<u32> {
    let scalar = unsafe { volume.GetMasterVolumeLevelScalar() }?;
    Ok((scalar * SCALE).round() as u32)
}

fn write_level(volume: &IAudioEndpointVolume, level: u32) -> ComResult<()> {
    unsafe { volume.SetMasterVolumeLevelScalar(level as f32 / SCALE, std::ptr::null()) }
}
