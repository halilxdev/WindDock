//! Window backdrop through the (undocumented) `SetWindowCompositionAttribute`
//! accent API, called directly so we control when and how it is applied.

use std::ffi::c_void;

use anyhow::{bail, Result};
use windows::core::{s, w};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

/// `WCA_ACCENT_POLICY`.
const WCA_ACCENT_POLICY: u32 = 19;

/// Accent states understood by the compositor.
pub const ACCENT_BLUR_BEHIND: u32 = 3;
pub const ACCENT_ACRYLIC_BLUR_BEHIND: u32 = 4;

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

/// Applies an accent (`state`) with a tint given as RGBA.
pub fn set_accent(hwnd: HWND, state: u32, tint: (u8, u8, u8, u8)) -> Result<()> {
    let (r, g, b, a) = tint;
    let mut policy = AccentPolicy {
        accent_state: state,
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

    // SAFETY: user32.dll is always loaded in a GUI process. The function pointer is
    // looked up by name and only used with the signature this export is known to have.
    let ok = unsafe {
        let user32 = LoadLibraryW(w!("user32.dll"))?;
        let Some(proc) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else {
            bail!("SetWindowCompositionAttribute is not available on this Windows version");
        };
        let set: SetWindowCompositionAttribute = std::mem::transmute(proc);
        // SAFETY (call): `data` and `policy` outlive the call and `size_of_data`
        // matches `AccentPolicy`; `hwnd` is a live window of this process.
        set(hwnd, &mut data)
    };
    if ok == 0 {
        bail!("SetWindowCompositionAttribute failed");
    }
    Ok(())
}
