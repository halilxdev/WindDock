//! A discreet frame drawn at the middle of the monitor while the dock is dragged, so the user
//! sees where the dock sticks when it comes back to the centre.
//!
//! It cannot be drawn by the dock's own page: the dock's window is cut to the size of the dock,
//! so anything outside it is clipped. Hence a small transparent window of its own, hidden the
//! rest of the time, placed on the rectangle the dock would take if it were centred.

use anyhow::{Context, Result};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::RECT;

use crate::appbar;
use crate::bars::Placement;

const LABEL: &str = "dock-target";

/// Creates the hidden frame window. Must run on the main thread (start-up).
pub fn create(app: &AppHandle) -> Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("WindDock")
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()
        .context("cannot create the dock target window")?;
    let hwnd = window.hwnd()?;
    appbar::strip_frame(hwnd);
    appbar::guard_frame(hwnd);
    // It must never take the focus away from whatever is being dragged.
    appbar::make_non_activating(hwnd);
    Ok(())
}

/// Shows the frame on `rect` (physical pixels), or hides it when `rect` is `None`.
pub fn show(app: &AppHandle, rect: Option<RECT>) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    match rect {
        Some(rect) => {
            let _ = appbar::place_window(hwnd, Placement { rect }, true);
        }
        None => appbar::hide_window(hwnd),
    }
}
