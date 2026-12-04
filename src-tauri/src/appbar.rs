//! AppBar registration (SHAppBarMessage): reserves a strip of the screen so
//! maximised windows stop above the bar instead of going under it.

use anyhow::{bail, Result};
use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

use crate::bars::Placement;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Shell::{
    DefSubclassProc, SHAppBarMessage, SetWindowSubclass, ABE_BOTTOM, ABM_NEW, ABM_REMOVE,
    ABM_SETPOS, APPBARDATA,
};
use windows::core::{w, PCWSTR};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowLongPtrW, GetWindowRect, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE,
    HWND_TOPMOST, SW_HIDE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, WM_NCACTIVATE, WM_NCPAINT, WM_USER, WS_CAPTION, WS_EX_NOACTIVATE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_THICKFRAME,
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

/// Moves and resizes the bar window onto `placement`, above everything, and clips it to
/// rounded corners of `placement.radius`.
pub fn place_window(hwnd: HWND, placement: Placement) -> Result<()> {
    let rc = placement.rect;
    let (width, height) = (rc.right - rc.left, rc.bottom - rc.top);
    // SAFETY: `hwnd` is a live window owned by this process; the flags only change
    // geometry, z-order and visibility, never activation. The region handle is handed
    // over to the window, which frees it: we must not delete it.
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            rc.left,
            rc.top,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )?;
        let diameter = placement.radius * 2;
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, diameter, diameter);
        SetWindowRgn(hwnd, Some(region), true);
    }
    Ok(())
}

/// Removes the title bar and frame bits from the bar window. The window is created without
/// decorations, but it was seen with `WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX |
/// WS_MAXIMIZEBOX` set (a real "Tauri App" title bar drawn behind the dock), so the style
/// is enforced here. Idempotent.
pub fn strip_frame(hwnd: HWND) {
    let frame = (WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
    // SAFETY: `hwnd` is a live window of this process; we only clear style bits, then ask
    // Windows to recompute the non-client area (FRAMECHANGED) without moving anything.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        if style & frame == 0 {
            return;
        }
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !frame);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// Window procedure hook that keeps Windows from ever drawing a frame on the bar. When the
/// window is activated, Windows repaints a title bar ("Tauri App" + buttons) behind the
/// dock even though the style has no caption: the non-client paint is swallowed, and
/// `WM_NCACTIVATE` is passed on with `lParam = -1`, the documented way to not repaint it.
unsafe extern "system" fn frame_guard(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_NCPAINT => LRESULT(0),
        // SAFETY: forwards the message we were given, unchanged except `lParam`.
        WM_NCACTIVATE => unsafe { DefSubclassProc(hwnd, msg, wparam, LPARAM(-1)) },
        // SAFETY: forwards the message we were given, unchanged.
        _ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
    }
}

/// Installs `frame_guard` on the bar window. Must run on the thread that owns the window
/// (the main thread). Idempotent: the same id replaces the previous hook.
pub fn guard_frame(hwnd: HWND) {
    // SAFETY: `hwnd` is a live window created on this thread; `frame_guard` has the exact
    // SUBCLASSPROC signature and lives for the whole program. The hook is removed by
    // Windows when the window is destroyed.
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(frame_guard), 1, 0);
    }
}

/// Really hides a window that `place_window` showed. Tauri's own `hide()` does nothing for
/// such a window: it believes the window is still hidden since it never showed it.
pub fn hide_window(hwnd: HWND) {
    // SAFETY: `hwnd` is a live window of this process; SW_HIDE only changes its visibility.
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

/// Makes clicks on the bar leave the focus where it was. Without it, a click would first
/// activate the bar, and "click the active window's button to minimise it" could never work.
pub fn make_non_activating(hwnd: HWND) {
    // SAFETY: `hwnd` is a live window of this process; we only add one extended style bit.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
    }
}

/// Gives the reserved space back to the desktop.
pub fn unregister(hwnd: HWND) {
    let mut data = appbar_data(hwnd, RECT::default());
    // SAFETY: `data` is fully initialised with a correct `cbSize`. If `hwnd` is not
    // registered the shell simply ignores the message.
    unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
}
