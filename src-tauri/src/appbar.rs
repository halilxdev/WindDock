//! AppBar registration (SHAppBarMessage): reserves a strip of the screen so
//! maximised windows stop above the bar instead of going under it.

use anyhow::{bail, Result};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_BOTTOM, ABM_GETTASKBARPOS, ABM_NEW, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW, WM_USER,
};

/// Message the shell would send us for AppBar events (not handled yet).
const CALLBACK_MESSAGE: u32 = WM_USER + 1;

fn appbar_data(hwnd: HWND, rc: RECT) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: CALLBACK_MESSAGE,
        uEdge: ABE_BOTTOM,
        rc,
        lParam: LPARAM(0),
    }
}

/// Top edge of the native taskbar when it is docked at the bottom of `monitor`,
/// otherwise the bottom of the monitor. Until the native bar is hidden (step 5)
/// our bar sits right above it.
fn bottom_limit(monitor: RECT) -> i32 {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        ..Default::default()
    };
    // SAFETY: `data` is fully initialised with a correct `cbSize`; ABM_GETTASKBARPOS
    // only writes the taskbar edge and rectangle into it.
    let found = unsafe { SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) } != 0;
    let on_this_monitor = data.rc.left < monitor.right && data.rc.right > monitor.left;
    if found && data.uEdge == ABE_BOTTOM && on_this_monitor && data.rc.top > monitor.top {
        data.rc.top
    } else {
        monitor.bottom
    }
}

/// Registers `hwnd` as an AppBar docked at the bottom of `monitor` and returns
/// the rectangle (physical pixels) the bar must occupy.
///
/// We deliberately skip ABM_QUERYPOS: it stacks the bar above every AppBar the
/// shell still remembers, including stale ones left by a killed instance, which
/// pushes the bar up and leaves a gap below it.
pub fn register_bottom(hwnd: HWND, monitor: RECT, height: i32) -> Result<RECT> {
    let bottom = bottom_limit(monitor);
    let rc = RECT {
        left: monitor.left,
        top: bottom - height,
        right: monitor.right,
        bottom,
    };
    let mut data = appbar_data(hwnd, rc);

    // SAFETY: `data` is a fully initialised APPBARDATA that lives for the whole
    // call, with a correct `cbSize`; `hwnd` is a live window owned by this process.
    if unsafe { SHAppBarMessage(ABM_NEW, &mut data) } == 0 {
        bail!("ABM_NEW failed: the shell refused the AppBar registration");
    }

    // SAFETY: same invariants as above; the shell only writes inside `data.rc`.
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
    if cfg!(debug_assertions) {
        eprintln!(
            "appbar: wanted ({},{})-({},{}), shell approved ({},{})-({},{})",
            rc.left, rc.top, rc.right, rc.bottom,
            data.rc.left, data.rc.top, data.rc.right, data.rc.bottom
        );
    }
    // The shell may shrink or shift the approved rectangle when it still remembers a
    // stale AppBar (killed instance). The bar must stay glued to the native taskbar
    // anyway, so we place the window on the rectangle we asked for.
    Ok(rc)
}

/// Moves and resizes the bar window onto `rc` (physical pixels), above everything.
pub fn place_window(hwnd: HWND, rc: RECT) -> Result<()> {
    // SAFETY: `hwnd` is a live window owned by this process; the flags only change
    // geometry, z-order and visibility, never activation.
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            rc.left,
            rc.top,
            rc.right - rc.left,
            rc.bottom - rc.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )?;
    }
    Ok(())
}

/// Gives the reserved space back to the desktop.
pub fn unregister(hwnd: HWND) {
    let mut data = appbar_data(hwnd, RECT::default());
    // SAFETY: `data` is fully initialised with a correct `cbSize`. If `hwnd` is not
    // registered the shell simply ignores the message.
    unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
}
