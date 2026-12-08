//! Windows asking for attention (what makes a button of the Windows taskbar flash orange: a
//! message, a finished download, an app that could not take the focus). Remembered until the
//! window is brought forward, so the dock can show it: with the native taskbar hidden, nothing
//! else would.
//!
//! Heard through a shell hook. Microsoft says `RegisterShellHookWindow` is "not intended for
//! general use": if a future Windows drops it, the dock just shows nothing.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use anyhow::{Result, bail};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GA_ROOTOWNER, GetAncestor, GetForegroundWindow,
    HSHELL_HIGHBIT, HSHELL_REDRAW, IsWindow, RegisterClassW, RegisterShellHookWindow,
    RegisterWindowMessageW, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
};
use windows::core::w;

/// The shell hook code for a flashing taskbar button (`HSHELL_FLASH` in `winuser.h`).
const FLASH: u32 = HSHELL_REDRAW | HSHELL_HIGHBIT;

/// Handles of the windows that asked for attention and have not been brought forward since.
static FLASHING: Mutex<Vec<i64>> = Mutex::new(Vec::new());
/// The id Windows gives the "SHELLHOOK" message, known at run time only (0 until then).
static SHELL_HOOK_MESSAGE: AtomicU32 = AtomicU32::new(0);

type Callback = Box<dyn Fn() + Send + Sync>;
static ON_CHANGE: OnceLock<Callback> = OnceLock::new();

/// The top-level window that owns `hwnd` (itself for a taskbar window).
fn root(hwnd: HWND) -> HWND {
    // SAFETY: GetAncestor only reads, and returns a null handle for an invalid one.
    unsafe { GetAncestor(hwnd, GA_ROOTOWNER) }
}

fn foreground() -> i64 {
    // SAFETY: reads the foreground window.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        0
    } else {
        root(hwnd).0 as isize as i64
    }
}

pub fn is_flashing(id: i64) -> bool {
    FLASHING.lock().is_ok_and(|list| list.contains(&id))
}

/// Forgets the windows that are gone, and the one now in front: its request is answered.
pub fn forget_answered() {
    let front = foreground();
    if let Ok(mut list) = FLASHING.lock() {
        list.retain(|&id| {
            // SAFETY: IsWindow accepts any value.
            id != front && unsafe { IsWindow(Some(HWND(id as isize as *mut _))) }.as_bool()
        });
    }
}

fn flashed(hwnd: HWND) {
    let owner = root(hwnd);
    let id = if owner.0.is_null() { hwnd } else { owner }.0 as isize as i64;
    if id == 0 || id == foreground() {
        return;
    }
    let added = FLASHING.lock().is_ok_and(|mut list| {
        let new = !list.contains(&id);
        if new {
            list.push(id);
        }
        new
    });
    if added && let Some(callback) = ON_CHANGE.get() {
        callback();
    }
}

unsafe extern "system" fn listener_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let hook = SHELL_HOOK_MESSAGE.load(Ordering::Relaxed);
    if hook != 0 && msg == hook && wparam.0 as u32 == FLASH {
        flashed(HWND(lparam.0 as *mut _));
    }
    // SAFETY: forwards the untouched message parameters we just received.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Calls `on_change` when a window starts asking for attention. Must be called from a thread
/// with a message loop (the event loop): the messages arrive through its queue.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) -> Result<()> {
    if ON_CHANGE.set(Box::new(on_change)).is_err() {
        bail!("attention watcher already installed");
    }
    // SAFETY: plain window-class registration and creation of a window that is never shown.
    // The class name is a static string and the procedure has the required signature; the
    // window lives as long as the process, like the shell hook registered on it.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(listener_proc),
            hInstance: instance.into(),
            lpszClassName: w!("WindDockAttentionWatcher"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            bail!("cannot register the attention watcher window class");
        }
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("WindDockAttentionWatcher"),
            w!(""),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        SHELL_HOOK_MESSAGE.store(RegisterWindowMessageW(w!("SHELLHOOK")), Ordering::Relaxed);
        if !RegisterShellHookWindow(window).as_bool() {
            bail!("RegisterShellHookWindow failed");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyWindow, DispatchMessageW, FLASHW_TRAY, FLASHWINFO, FlashWindowEx, MSG, PM_REMOVE,
        PeekMessageW, SW_SHOWNOACTIVATE, ShowWindow, WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW,
    };

    use super::*;

    /// Handles the messages that arrive during `time`.
    fn pump(time: Duration) {
        let end = Instant::now() + time;
        let mut message = MSG::default();
        while Instant::now() < end {
            // SAFETY: `message` is a writable MSG, and only read back after a successful peek.
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    #[ignore = "creates an off-screen window on this desktop and makes it flash"]
    fn hears_a_window_that_flashes() {
        watch(|| {}).expect("watch");
        // SAFETY: a window of the predefined STATIC class, destroyed below; FLASHWINFO is
        // fully initialised, with its own size.
        unsafe {
            let window = CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("WindDock flash test"),
                WS_OVERLAPPEDWINDOW,
                -32000,
                -32000,
                200,
                100,
                None,
                None,
                None,
                None,
            )
            .expect("test window");
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            pump(Duration::from_millis(500));
            let id = window.0 as isize as i64;
            assert!(!is_flashing(id));
            let info = FLASHWINFO {
                cbSize: size_of::<FLASHWINFO>() as u32,
                hwnd: window,
                dwFlags: FLASHW_TRAY,
                uCount: 3,
                dwTimeout: 200,
            };
            let _ = FlashWindowEx(&info);
            pump(Duration::from_millis(1500));
            let heard = is_flashing(id);
            DestroyWindow(window).expect("destroy");
            assert!(heard, "no HSHELL_FLASH for the test window");
            forget_answered();
            assert!(!is_flashing(id), "a destroyed window is forgotten");
        }
    }
}
