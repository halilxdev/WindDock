//! The Windows blur behind the full-screen Start screen.
//!
//! Through the (undocumented but long-standing) `SetWindowCompositionAttribute` accent API,
//! as the first versions of the dock did. Windows' blurs ignore rounded corners, which is why
//! the dock dropped them (see `docs/DECISIONS.md`); the Start screen covers a whole monitor, a
//! plain rectangle, so the blur fits it. Every other popup turns the blur off again.

use std::ffi::c_void;

use anyhow::{Result, bail};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{s, w};

/// `WCA_ACCENT_POLICY`.
const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: u32 = 0;
const ACCENT_ACRYLIC_BLUR_BEHIND: u32 = 4;
/// Tints (RGBA) handed to the compositor for dark and light themes; the CSS overlay
/// (`--start-overlay`) adds the rest of the shade.
const TINT_DARK: (u8, u8, u8, u8) = (14, 14, 18, 70);
const TINT_LIGHT: (u8, u8, u8, u8) = (236, 238, 244, 70);

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    data: *mut c_void,
    size_of_data: usize,
}

type SetWindowCompositionAttribute =
    unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;

/// Turns the blur behind `hwnd` on or off, tinted for a `light` or a dark theme. Call it once
/// the window is shown: Windows resets the accent of a window that is shown afterwards.
pub fn set_blur(hwnd: HWND, on: bool, light: bool) -> Result<()> {
    let (r, g, b, a) = if light { TINT_LIGHT } else { TINT_DARK };
    let mut policy = AccentPolicy {
        accent_state: if on {
            ACCENT_ACRYLIC_BLUR_BEHIND
        } else {
            ACCENT_DISABLED
        },
        accent_flags: 0,
        // The compositor expects 0xAABBGGRR.
        gradient_color: u32::from_le_bytes([r, g, b, a]),
        animation_id: 0,
    };
    let mut data = WindowCompositionAttribData {
        attrib: WCA_ACCENT_POLICY,
        data: (&mut policy as *mut AccentPolicy).cast(),
        size_of_data: size_of::<AccentPolicy>(),
    };
    // SAFETY: user32.dll is always loaded in a GUI process. The function is looked up by name
    // and only called with the signature this export is known to have; `data` and `policy`
    // outlive the call and `size_of_data` matches `AccentPolicy`; `hwnd` is a window of ours.
    let ok = unsafe {
        let user32 = LoadLibraryW(w!("user32.dll"))?;
        let Some(proc) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else {
            bail!("SetWindowCompositionAttribute is not available on this Windows version");
        };
        let set: SetWindowCompositionAttribute = std::mem::transmute(proc);
        set(hwnd, &mut data)
    };
    if ok == 0 {
        bail!("SetWindowCompositionAttribute failed");
    }
    Ok(())
}
