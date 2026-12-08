//! The Windows key opens WinDock's Start popup instead of the Windows Start menu.
//!
//! Windows opens its own menu when a Windows key goes up with no other key pressed since it
//! went down. A low-level keyboard hook sees every key before Windows acts on it, so:
//! - the Windows key going down is let through untouched (every shortcut, Win+L included, keeps
//!   working exactly as before, nothing is held back);
//! - when it goes up with no other key in between, the hook swallows that key-up, and right
//!   after (from the hook thread's message loop, never from inside the hook) sends an unassigned
//!   key followed by the key-up. Windows then sees "Windows key + some key", not a lone Windows
//!   key, and keeps its menu closed; the app opens its popup instead.
//!
//! The hook runs in a small helper process (this same executable, started with `--key-helper`),
//! not in the app: measured on the dev machine, a low-level hook does not see the keys at all
//! while a window of its own process is in the foreground (our Start popup, the settings), so the
//! second press of the Windows key used to open the native menu. The helper has no window, so it
//! is never in the foreground. It tells the app through a named event, and quits when the app
//! ends. See `docs/DECISIONS.md` for the measurements. No admin right, no registry.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use tauri::AppHandle;
use windows::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, GetCurrentThreadId, INFINITE, OpenEventW, OpenProcess,
    PROCESS_SYNCHRONIZE, SetEvent, WaitForSingleObject,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW,
    KBDLLHOOKSTRUCT, MSG, PostThreadMessageW, SetWindowsHookExW, TranslateMessage, WH_KEYBOARD_LL,
    WM_APP, WM_KEYDOWN, WM_SYSKEYDOWN,
};
use windows::core::HSTRING;

use crate::popups;

/// Argument that starts this executable as the key helper, followed by the app's pid.
const HELPER_ARG: &str = "--key-helper";
/// Marker in `dwExtraInfo` of the keys the helper sends itself ("WDCK").
const OWN_KEY: usize = 0x5744_434B;
/// A key code no keyboard sends: pressing it "uses" the Windows key.
const UNASSIGNED: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
/// Posted to the hook thread: a Windows key went up alone (`wParam` = its key code).
const LONE_WINDOWS_KEY: u32 = WM_APP + 1;
/// Posted to the hook thread: a Windows key went up after another key (a shortcut).
const USED_WINDOWS_KEY: u32 = WM_APP + 2;
/// A held key repeats at least this often (Windows' longest repeat delay is 1 s).
const REPEAT_GAP_MS: u32 = 1500;

/// Win+N: the notification center, whose button lives in the Windows taskbar, hidden under
/// WindDock. Sent with our marker, so that the key helper lets the keys through.
#[tauri::command]
pub fn open_notification_center() {
    let n = VIRTUAL_KEY(u16::from(b'N'));
    let inputs = [
        key(VK_LWIN, false),
        key(n, false),
        key(n, true),
        key(VK_LWIN, true),
    ];
    // SAFETY: a valid slice of INPUT structs, given with the size of one INPUT.
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

/// Name of the event the helper sets when the Windows key was pressed alone.
fn event_name(app_pid: u32) -> HSTRING {
    HSTRING::from(format!("Local\\WindDock.WindowsKey.{app_pid}"))
}

/// A kernel handle moved to another thread.
struct SendableHandle(HANDLE);
// SAFETY: a kernel handle (event, process) can be used from any thread of the process.
unsafe impl Send for SendableHandle {}

// ------------------------------------------------------------------------- app side

/// Starts the helper and opens the Start popup each time it reports a lone Windows key.
pub fn start(app: &AppHandle) {
    let pid = std::process::id();
    // SAFETY: creates a named auto-reset event; the handle is then owned by the thread below
    // for as long as the app runs.
    let event = match unsafe { CreateEventW(None, false, false, &event_name(pid)) } {
        Ok(event) => event,
        Err(err) => {
            crate::log_error!("cannot create the Windows key event: {err}");
            return;
        }
    };
    if let Err(err) = spawn_helper(pid) {
        crate::log_error!("cannot start the key helper: {err}");
        // SAFETY: closes the handle created above, used by nobody else.
        unsafe {
            let _ = CloseHandle(event);
        }
        return;
    }
    let app = app.clone();
    let event = SendableHandle(event);
    std::thread::spawn(move || {
        let event = event;
        // SAFETY: waits on the event handle created above, which is never closed.
        while unsafe { WaitForSingleObject(event.0, INFINITE) } == WAIT_OBJECT_0 {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || popups::open_start_from_keyboard(&handle));
        }
    });
}

fn spawn_helper(app_pid: u32) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    std::process::Command::new(std::env::current_exe()?)
        .arg(HELPER_ARG)
        .arg(app_pid.to_string())
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .map(|_| ())
}

// ------------------------------------------------------------------------- helper side

/// The helper's hook thread (the helper is a separate process: these statics are its own).
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
/// A Windows key is down, and whether another key was pressed since.
static WIN_DOWN: AtomicBool = AtomicBool::new(false);
static OTHER_KEY: AtomicBool = AtomicBool::new(false);
/// Time of the last Windows key-down seen, in the milliseconds of the keyboard events.
static LAST_DOWN: AtomicU32 = AtomicU32::new(0);

/// Whether a Windows key-down starts a press, rather than repeating the one being held. A release
/// can go unseen (Win+L: the key goes up on the lock screen): without the delay, the next press
/// would still count as that shortcut and let the Windows menu open.
fn starts_press(was_down: bool, since_last_down_ms: u32) -> bool {
    !was_down || since_last_down_ms > REPEAT_GAP_MS
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = if up {
        KEYEVENTF_KEYUP
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    if vk == VK_LWIN || vk == VK_RWIN {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: flags,
                dwExtraInfo: OWN_KEY,
                ..Default::default()
            },
        },
    }
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        // SAFETY: for a WH_KEYBOARD_LL hook with `code >= 0`, `lparam` points to a
        // KBDLLHOOKSTRUCT that is valid for the duration of this call.
        let event = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        // Our own keys pass; other injected keys (on-screen keyboard...) count as real ones.
        if event.dwExtraInfo != OWN_KEY {
            let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let vk = VIRTUAL_KEY(event.vkCode as u16);
            if vk == VK_LWIN || vk == VK_RWIN {
                if down {
                    // The repeats of a held key change nothing.
                    let since = event
                        .time
                        .wrapping_sub(LAST_DOWN.swap(event.time, Ordering::SeqCst));
                    if starts_press(WIN_DOWN.swap(true, Ordering::SeqCst), since) {
                        OTHER_KEY.store(false, Ordering::SeqCst);
                    }
                } else if WIN_DOWN.swap(false, Ordering::SeqCst) {
                    let thread = HOOK_THREAD.load(Ordering::SeqCst);
                    if OTHER_KEY.load(Ordering::SeqCst) {
                        // SAFETY: posts a plain message (no pointer) to our own hook thread.
                        let _ = unsafe {
                            PostThreadMessageW(thread, USED_WINDOWS_KEY, WPARAM(0), LPARAM(0))
                        };
                        // SAFETY: passes the event on, with the arguments we received.
                        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
                    }
                    // SAFETY: posts a plain message (no pointer) to our own hook thread.
                    let posted = thread != 0
                        && unsafe {
                            PostThreadMessageW(
                                thread,
                                LONE_WINDOWS_KEY,
                                WPARAM(usize::from(vk.0)),
                                LPARAM(0),
                            )
                        }
                        .is_ok();
                    // Swallow the key-up only if it is sure to be sent again just after.
                    if posted {
                        return LRESULT(1);
                    }
                }
            } else if down && WIN_DOWN.load(Ordering::SeqCst) {
                OTHER_KEY.store(true, Ordering::SeqCst);
            }
        }
    }
    // SAFETY: passes the event on to the next hook, with the arguments we received.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Temporary diagnostic while the Windows menu is reported to open again: writes to the log what
/// became of a lone Windows key. Only the Windows key is ever logged, never what is typed. Runs
/// on its own thread: the hook thread must answer Windows at once.
fn trace_lone_key(sent: u32) {
    std::thread::spawn(move || {
        let mut native = false;
        for _ in 0..30 {
            // SAFETY: a plain read of the foreground window handle.
            let front = unsafe { GetForegroundWindow() };
            native |= crate::window_tracker::exe_path(front).is_some_and(|path| {
                let path = path.to_ascii_lowercase();
                path.ends_with("searchhost.exe") || path.ends_with("startmenuexperiencehost.exe")
            });
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        crate::log_info!("Windows key: alone, {sent}/3 keys sent, Windows menu seen: {native}");
    });
}

/// If this process was started as the key helper, runs it until the app ends and returns
/// `true` (the caller then exits instead of starting the app).
pub fn run_if_helper() -> bool {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some(HELPER_ARG) {
        return false;
    }
    let Some(app_pid) = args.next().and_then(|text| text.parse::<u32>().ok()) else {
        return true;
    };

    // Quit when the app ends (killed or not): nobody would open the popup any more.
    // SAFETY: opens a handle on the app process with the one right needed to wait on it.
    let Ok(app_process) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, app_pid) }) else {
        return true;
    };
    let app_process = SendableHandle(app_process);
    std::thread::spawn(move || {
        let app_process = app_process;
        // SAFETY: waits on the handle opened above.
        unsafe { WaitForSingleObject(app_process.0, INFINITE) };
        std::process::exit(0);
    });

    // SAFETY: opens the event the app created before starting us, with the right to set it.
    let Ok(event) = (unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &event_name(app_pid)) }) else {
        return true;
    };

    // SAFETY: installs a global low-level keyboard hook and pumps this thread's messages for as
    // long as the helper runs; the hook function above has the required signature. `inputs`
    // is a valid slice of INPUT structs with the size of one INPUT, as SendInput requires, and
    // `event` stays open for the whole loop.
    unsafe {
        HOOK_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        let Ok(module) = GetModuleHandleW(None) else {
            return true;
        };
        if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), Some(module.into()), 0).is_err() {
            crate::log_error!("cannot install the keyboard hook");
            return true;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == LONE_WINDOWS_KEY {
                // Mask the Windows key, release it, then tell the app.
                let vk = VIRTUAL_KEY(message.wParam.0 as u16);
                let inputs = [key(UNASSIGNED, false), key(UNASSIGNED, true), key(vk, true)];
                let sent = SendInput(&inputs, size_of::<INPUT>() as i32);
                // This process just handled the key: let the app take the foreground for its
                // Start popup (otherwise typing can stay in the previous app).
                let _ = AllowSetForegroundWindow(app_pid);
                let _ = SetEvent(event);
                trace_lone_key(sent);
                continue;
            }
            if message.message == USED_WINDOWS_KEY {
                // Temporary diagnostic (see `trace_lone_key`).
                std::thread::spawn(|| crate::log_info!("Windows key: released after another key"));
                continue;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missed_release_does_not_hide_the_next_press() {
        assert!(starts_press(false, 10));
        // A held key repeating.
        assert!(!starts_press(true, 30));
        assert!(!starts_press(true, 1000));
        // Still "down" long after: the release was never seen.
        assert!(starts_press(true, 60_000));
    }
}
