//! AppBar registration (SHAppBarMessage): reserves a strip of the screen so
//! maximised windows stop above the bar instead of going under it.

use anyhow::{bail, Result};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_BOTTOM, ABM_NEW, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
};
use windows::core::{w, PCWSTR};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    WM_USER,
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

/// Top edge of the native taskbar docked at the bottom of `monitor` (the primary
/// monitor has `Shell_TrayWnd`, the others `Shell_SecondaryTrayWnd`), if any.
fn native_taskbar_top(monitor: RECT) -> Option<i32> {
    let width = monitor.right - monitor.left;
    let height = monitor.bottom - monitor.top;
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut previous = None;
        // SAFETY: FindWindowExW only reads the static class name and the window handle
        // returned by the previous iteration; a stale handle just ends the search.
        while let Ok(hwnd) = unsafe { FindWindowExW(None, previous, class, PCWSTR::null()) } {
            previous = Some(hwnd);
            let mut rc = RECT::default();
            // SAFETY: `rc` is a valid, writable RECT and `hwnd` was just returned by Windows.
            if unsafe { GetWindowRect(hwnd, &mut rc) }.is_err() {
                continue;
            }
            let spans_monitor = rc.left >= monitor.left - 2
                && rc.right <= monitor.right + 2
                && rc.right - rc.left >= width / 2;
            let at_bottom = rc.bottom >= monitor.bottom - 2 && rc.top > monitor.top + height / 2;
            if spans_monitor && at_bottom {
                return Some(rc.top);
            }
        }
    }
    None
}

/// Registers `hwnd` as an AppBar. Done once, when the bar window is created: repeating
/// REMOVE + NEW on every layout change makes the shell shuffle the other bars.
pub fn register(hwnd: HWND) -> Result<()> {
    let mut data = appbar_data(hwnd, RECT::default());
    // SAFETY: `data` is a fully initialised APPBARDATA that lives for the whole
    // call, with a correct `cbSize`; `hwnd` is a live window owned by this process.
    if unsafe { SHAppBarMessage(ABM_NEW, &mut data) } == 0 {
        bail!("ABM_NEW failed: the shell refused the AppBar registration");
    }
    Ok(())
}

/// Reserves a strip at the bottom of `monitor`, just above that monitor's native
/// taskbar, and returns the rectangle (physical pixels) the bar window must occupy.
///
/// We deliberately skip ABM_QUERYPOS: it stacks the bar above every AppBar the shell
/// still remembers, including stale ones left by a killed instance, which pushes the
/// bar up and leaves a gap below it.
pub fn reserve_bottom(hwnd: HWND, monitor: RECT, height: i32) -> RECT {
    let bottom = native_taskbar_top(monitor).unwrap_or(monitor.bottom);
    let rc = RECT {
        left: monitor.left,
        top: bottom - height,
        right: monitor.right,
        bottom,
    };
    let mut data = appbar_data(hwnd, rc);
    // SAFETY: same invariants as in `register`; the shell only writes inside `data.rc`.
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
    // The shell may shift the approved rectangle (other AppBars, stale registrations).
    // The bar must stay glued to the native taskbar anyway, so the caller places the
    // window on the rectangle we asked for.
    rc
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
