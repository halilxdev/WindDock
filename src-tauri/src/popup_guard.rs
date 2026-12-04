//! Closes the popup when the user clicks outside of it or presses Escape.
//!
//! This does not rely on window focus (events about it are unreliable for a popup opened
//! from a bar that never takes the focus): a short-lived thread watches the mouse buttons
//! and the Escape key while the popup is open.

use std::ffi::c_void;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_ESCAPE, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

use crate::popups;

const POLL: Duration = Duration::from_millis(15);

fn is_down(key: VIRTUAL_KEY) -> bool {
    // SAFETY: GetAsyncKeyState only reads the keyboard / mouse state.
    // The high bit of the result is set while the key is down.
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn any_button_down() -> bool {
    is_down(VK_LBUTTON) || is_down(VK_RBUTTON) || is_down(VK_MBUTTON)
}

/// Whether the mouse cursor is over the window `hwnd` (physical pixels).
fn cursor_over(hwnd: HWND) -> bool {
    let mut point = POINT::default();
    let mut rect = RECT::default();
    // SAFETY: both out-pointers are valid for the duration of the calls; `hwnd` is a
    // window of this process (if it is gone the call fails and we report "not over").
    let ok = unsafe { GetCursorPos(&mut point).is_ok() && GetWindowRect(hwnd, &mut rect).is_ok() };
    ok && point.x >= rect.left
        && point.x < rect.right
        && point.y >= rect.top
        && point.y < rect.bottom
}

/// Starts watching for the popup opened as `generation`. The thread ends by itself as soon
/// as the popup closes or another one opens (the generation changes).
pub fn start(app: &AppHandle, hwnd: HWND, generation: u64) {
    let app = app.clone();
    // A raw window handle is not `Send`: pass it as a number and rebuild it in the thread.
    let raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let hwnd = HWND(raw as *mut c_void);
        // Start from the current state so that a button still held from the click that
        // opened the popup is not taken for a click outside.
        let mut was_down = any_button_down();
        let mut escape_was_down = is_down(VK_ESCAPE);
        loop {
            std::thread::sleep(POLL);
            if app.state::<popups::PopupState>().generation() != generation {
                return;
            }
            let down = any_button_down();
            let escape = is_down(VK_ESCAPE);
            let clicked_outside = down && !was_down && !cursor_over(hwnd);
            let escape_pressed = escape && !escape_was_down;
            was_down = down;
            escape_was_down = escape;
            if clicked_outside || escape_pressed {
                let target = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let _ = popups::hide_if(&target, generation);
                });
                return;
            }
        }
    });
}
