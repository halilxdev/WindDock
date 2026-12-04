//! The Windows key opens WinDock's Start popup instead of the Windows Start menu.
//!
//! Windows opens its own menu when the Windows key is pressed and released with no other key
//! in between, and it learns about the key presses before a keyboard hook can hold them back
//! (measured: swallowing the key in the hook does not prevent the menu). What does work is
//! pressing another key in between. So, as soon as the Windows key goes down, a harmless
//! unassigned key is tapped: Windows then sees a shortcut, not a lone Windows key, and keeps its
//! menu closed. When the Windows key is released and no real key was pressed meanwhile, we
//! open our popup. Real shortcuts (Win+E, Win+D...) are untouched. No admin right is needed.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use tauri::AppHandle;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, KBDLLHOOKSTRUCT,
    LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::popups;

static APP: OnceLock<AppHandle> = OnceLock::new();
/// A Windows key is held, and whether a real key was pressed meanwhile.
static WIN_DOWN: AtomicBool = AtomicBool::new(false);
static OTHER_KEY: AtomicBool = AtomicBool::new(false);

/// A key code no key sends: tapping it "uses" the Windows key.
const UNASSIGNED: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

fn tap_unassigned() {
    let key = |up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: UNASSIGNED,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                ..Default::default()
            },
        },
    };
    let inputs = [key(false), key(true)];
    // SAFETY: `inputs` is a valid slice of initialised INPUT structs and the size argument
    // is the size of one INPUT, as SendInput requires.
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: for a WH_KEYBOARD_LL hook with `code >= 0`, `lparam` points to a KBDLLHOOKSTRUCT
    // that is valid for the duration of this call.
    let event = (code >= 0).then(|| unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) });
    // The keys we inject ourselves are not looked at.
    if let Some(event) = event.filter(|event| event.flags.0 & LLKHF_INJECTED.0 == 0) {
        let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let is_win = event.vkCode == u32::from(VK_LWIN.0) || event.vkCode == u32::from(VK_RWIN.0);
        if is_win {
            if down {
                // The repeats of a held key are ignored.
                if !WIN_DOWN.swap(true, Ordering::SeqCst) {
                    OTHER_KEY.store(false, Ordering::SeqCst);
                    tap_unassigned();
                }
            } else if WIN_DOWN.swap(false, Ordering::SeqCst)
                && !OTHER_KEY.load(Ordering::SeqCst)
                && let Some(app) = APP.get()
            {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || popups::open_start_from_keyboard(&handle));
            }
        } else if down && WIN_DOWN.load(Ordering::SeqCst) {
            OTHER_KEY.store(true, Ordering::SeqCst);
        }
    }
    // SAFETY: passes the event on to the next hook, with the arguments we received.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Installs the hook on its own thread (a hook needs a thread that pumps messages).
pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    std::thread::spawn(|| {
        // SAFETY: installs a global low-level keyboard hook and pumps this thread's messages
        // for as long as the app runs; the hook function above has the required signature.
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else { return };
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), Some(module.into()), 0).is_err() {
                eprintln!("cannot install the keyboard hook");
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    });
}
