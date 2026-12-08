//! AppBar registration (SHAppBarMessage): reserves a strip of the screen so
//! maximised windows stop above the bar instead of going under it.

use anyhow::{Result, bail};
use windows::Win32::Graphics::Gdi::SetWindowRgn;

use crate::bars::Placement;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VK_MENU,
};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABM_NEW, ABM_REMOVE, ABM_SETPOS, APPBARDATA, DefSubclassProc,
    SHAppBarMessage, SetWindowSubclass,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GWL_EXSTYLE, GWL_STYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, HWND_TOPMOST, IsHungAppWindow, IsWindowVisible, SW_HIDE,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_NCACTIVATE, WM_NCPAINT,
    WM_USER, WS_CAPTION, WS_EX_NOACTIVATE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_THICKFRAME,
};
use windows::core::{PCWSTR, w};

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
    // Hidden by us: the dock goes to the bottom of the monitor.
    if crate::native_taskbar::is_hidden() {
        return None;
    }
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

/// The strip a bar occupies at the bottom of `monitor` (above the native taskbar if it is
/// shown), without telling the shell anything: nothing is reserved.
pub fn bottom_strip(monitor: RECT, height: i32) -> RECT {
    let bottom = native_taskbar_top(monitor).unwrap_or(monitor.bottom);
    RECT {
        left: monitor.left,
        top: bottom - height,
        right: monitor.right,
        bottom,
    }
}

/// Reserves a strip at the bottom of `monitor`, just above that monitor's native
/// taskbar, and returns the rectangle (physical pixels) the bar window must occupy.
///
/// We deliberately skip ABM_QUERYPOS: it stacks the bar above every AppBar the shell
/// still remembers, including stale ones left by a killed instance, which pushes the
/// bar up and leaves a gap below it.
pub fn reserve_bottom(hwnd: HWND, monitor: RECT, height: i32) -> RECT {
    let rc = bottom_strip(monitor, height);
    let mut data = appbar_data(hwnd, rc);
    // SAFETY: same invariants as in `register`; the shell only writes inside `data.rc`.
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
    // The shell may shift the approved rectangle (other AppBars, stale registrations).
    // The bar must stay glued to the native taskbar anyway, so the caller places the
    // window on the rectangle we asked for.
    rc
}

/// Reserves the strip `rc` along the left (or right) edge of its monitor for a sidebar, so that
/// maximised windows stop beside it. The shell clips a side AppBar only by other side ones: the
/// dock's strip at the bottom does not shorten it (and the dock ignores what the shell approves
/// for it, see `reserve_bottom`).
pub fn reserve_side(hwnd: HWND, rc: RECT, left: bool) {
    let mut data = APPBARDATA {
        uEdge: if left { ABE_LEFT } else { ABE_RIGHT },
        ..appbar_data(hwnd, rc)
    };
    // SAFETY: same invariants as in `register`; the shell only writes inside `data.rc`.
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
}

/// Moves and resizes the bar window onto `placement`, above everything. The window has no
/// region: the page draws the rounded corners itself, anti-aliased (a region would cut them
/// into a staircase). `show` false moves it without showing it (a hidden
/// dock keeps its place ready, so that showing it is instant).
pub fn place_window(hwnd: HWND, placement: Placement, show: bool) -> Result<()> {
    let rc = placement.rect;
    let (width, height) = (rc.right - rc.left, rc.bottom - rc.top);
    // SAFETY: `hwnd` is a live window owned by this process; the flags only change
    // geometry, z-order and visibility, never activation. A null region removes any region
    // an earlier version of the window had.
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            rc.left,
            rc.top,
            width,
            height,
            if show {
                SWP_NOACTIVATE | SWP_SHOWWINDOW
            } else {
                SWP_NOACTIVATE
            },
        )?;
        SetWindowRgn(hwnd, None, true);
    }
    Ok(())
}

/// Removes the title bar and frame bits from the bar window. The window is created without
/// decorations, but it was seen with `WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX |
/// WS_MAXIMIZEBOX` set (a real "Tauri App" title bar drawn behind the dock), so the style
/// is enforced here. Idempotent.
pub fn strip_frame(hwnd: HWND) {
    let frame =
        (WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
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

/// Whether the window is on screen (visible, whatever the state Tauri believes).
pub fn is_shown(hwnd: HWND) -> bool {
    // SAFETY: a plain read on a window handle; an invalid one just gives false.
    unsafe { IsWindowVisible(hwnd).as_bool() }
}

/// Puts a window above the other topmost ones, without showing or activating it.
pub fn raise_window(hwnd: HWND) {
    // SAFETY: `hwnd` is a live window of this process; only its z-order changes.
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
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

/// Called when one of our windows has just been hidden: if it was the foreground window, a
/// hidden window keeps the keyboard (nothing receives what the user types, and Windows no
/// longer lets keyboard hooks see the keys), so the focus goes back to `previous` (the app the
/// user was in), or to the taskbar.
pub fn give_back_foreground(hidden: HWND, previous: HWND) {
    // SAFETY: plain focus calls on window handles; an invalid handle just makes them fail.
    unsafe {
        if GetForegroundWindow() != hidden {
            return;
        }
        let target = if !previous.0.is_null() && IsWindowVisible(previous).as_bool() {
            previous
        } else {
            FindWindowExW(None, None, w!("Shell_TrayWnd"), PCWSTR::null()).unwrap_or_default()
        };
        if !target.0.is_null() {
            let _ = SetForegroundWindow(target);
        }
    }
}

/// At start-up a window of ours that is still hidden can hold the foreground. Gives it back.
pub fn release_hidden_foreground(previous: HWND) {
    // SAFETY: reads the foreground window and its visibility; no pointer is kept.
    let front = unsafe { GetForegroundWindow() };
    // SAFETY: same.
    let hidden = unsafe { !front.0.is_null() && !IsWindowVisible(front).as_bool() };
    if hidden && crate::window_tracker::process_id(front) == std::process::id() {
        give_back_foreground(front, previous);
    }
}

/// Started at sign-in (see `autostart.rs`), the app can run before Explorer has made its
/// taskbars, which the bars are placed against: waits for them (at most `limit`). Returns at
/// once when Explorer is already there.
pub fn wait_for_shell(limit: std::time::Duration) {
    let start = std::time::Instant::now();
    let mut waited = false;
    // SAFETY: FindWindowExW only reads a static class name.
    while unsafe { FindWindowExW(None, None, w!("Shell_TrayWnd"), PCWSTR::null()) }.is_err() {
        if start.elapsed() >= limit {
            return;
        }
        waited = true;
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    if waited {
        // The taskbar of the other monitors comes a moment after the main one.
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
}

/// Gives the keyboard focus to `hwnd` even though another program is in front. Windows only
/// lets the foreground program do that, so we briefly share its input queue.
pub fn force_foreground(hwnd: HWND) {
    // SAFETY: plain focus calls on live windows; the input queues attached below are
    // detached again before returning; each SendInput gets a valid one-element INPUT slice
    // with the size of one INPUT.
    unsafe {
        let front = GetForegroundWindow();
        if front == hwnd {
            return;
        }
        let front_thread = GetWindowThreadProcessId(front, None);
        let this_thread = GetCurrentThreadId();
        // Sharing the input queue of a hung window would hang us with it (and two windows
        // doing this to each other at once hang both): never attach to a hung window.
        let attached = !IsHungAppWindow(front).as_bool()
            && front_thread != 0
            && front_thread != this_thread
            && AttachThreadInput(this_thread, front_thread, true).as_bool();
        let _ = SetForegroundWindow(hwnd);
        if attached {
            let _ = AttachThreadInput(this_thread, front_thread, false);
        }
        if GetForegroundWindow() != hwnd {
            // Windows refused (its focus lock, typical right after sign-in when another app
            // just started): holding Alt while asking lifts that lock. Alt is released once our
            // window is in front, so the other app never sees a lone Alt (no menu bar opens).
            let alt = |up: bool| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_MENU,
                        dwFlags: if up {
                            KEYEVENTF_KEYUP
                        } else {
                            KEYBD_EVENT_FLAGS(0)
                        },
                        ..Default::default()
                    },
                },
            };
            SendInput(&[alt(false)], size_of::<INPUT>() as i32);
            let _ = SetForegroundWindow(hwnd);
            SendInput(&[alt(true)], size_of::<INPUT>() as i32);
        }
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
