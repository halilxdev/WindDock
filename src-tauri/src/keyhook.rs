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
    AllowSetForegroundWindow, CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, MSG,
    PostThreadMessageW, SetWindowsHookExW, TranslateMessage, WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN,
    WM_SYSKEYDOWN,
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
                    if !WIN_DOWN.swap(true, Ordering::SeqCst) {
                        OTHER_KEY.store(false, Ordering::SeqCst);
                    }
                } else if WIN_DOWN.swap(false, Ordering::SeqCst)
                    && !OTHER_KEY.load(Ordering::SeqCst)
                {
                    let thread = HOOK_THREAD.load(Ordering::SeqCst);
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
                SendInput(&inputs, size_of::<INPUT>() as i32);
                // This process just handled the key: let the app take the foreground for its
                // Start popup (otherwise typing can stay in the previous app).
                let _ = AllowSetForegroundWindow(app_pid);
                let _ = SetEvent(event);
                continue;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    true
}
