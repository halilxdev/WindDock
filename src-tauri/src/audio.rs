//! Master volume of the default playback device (Core Audio).
//!
//! Commands are synchronous, so they run on the main thread, where COM is already
//! initialised by the webview.

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

/// Mirrored by `VolumeState` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct VolumeState {
    /// 0 to 100.
    pub level: u32,
    pub muted: bool,
}

/// The volume control of the current default playback device.
fn endpoint() -> Result<IAudioEndpointVolume> {
    // SAFETY: standard COM activation of the system device enumerator; every returned
    // interface is owned (and released on drop) by the `windows` crate wrappers.
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .context("cannot create the audio device enumerator")?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .context("no default playback device")?;
        device
            .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            .context("cannot open the volume control")
    }
}

fn read() -> Result<VolumeState> {
    let volume = endpoint()?;
    // SAFETY: plain reads on a live COM interface.
    let (scalar, muted) = unsafe {
        (
            volume.GetMasterVolumeLevelScalar()?,
            volume.GetMute()?.as_bool(),
        )
    };
    Ok(VolumeState {
        level: (scalar * 100.0).round().clamp(0.0, 100.0) as u32,
        muted,
    })
}

#[tauri::command]
pub fn get_volume() -> Result<VolumeState, String> {
    read().map_err(|err| format!("{err:#}"))
}

/// The docks follow a change made from our own controls at once, not at their next read.
fn announce(app: &AppHandle) {
    if let Ok(state) = read() {
        let _ = app.emit("volume-changed", state);
    }
}

#[tauri::command]
pub fn set_volume(app: AppHandle, level: u32) -> Result<(), String> {
    let scalar = level.min(100) as f32 / 100.0;
    let volume = endpoint().map_err(|err| format!("{err:#}"))?;
    // SAFETY: `volume` is a live COM interface; a null event context is allowed.
    unsafe { volume.SetMasterVolumeLevelScalar(scalar, std::ptr::null()) }
        .map_err(|err| err.to_string())?;
    // Raising the volume of a muted device is expected to unmute it.
    if scalar > 0.0 {
        // SAFETY: same as above.
        let _ = unsafe { volume.SetMute(false, std::ptr::null()) };
    }
    announce(&app);
    Ok(())
}

#[tauri::command]
pub fn set_muted(app: AppHandle, muted: bool) -> Result<(), String> {
    let volume = endpoint().map_err(|err| format!("{err:#}"))?;
    // SAFETY: `volume` is a live COM interface; a null event context is allowed.
    unsafe { volume.SetMute(muted, std::ptr::null()) }.map_err(|err| err.to_string())?;
    announce(&app);
    Ok(())
}
