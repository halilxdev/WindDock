//! "Hidden dock": a bar that reserves no space and only shows while the mouse touches the
//! bottom edge of its monitor. It hides again once the mouse has left it for a moment.
//!
//! One polling loop reads the cursor: that is cheap, and it needs no mouse hook.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use tauri::AppHandle;
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::{bars, fullscreen, popups, widgets};

const POLL: Duration = Duration::from_millis(50);
/// How long the mouse must stay away from the dock before it hides.
const HIDE_DELAY: Duration = Duration::from_millis(450);
/// Height of the trigger line at the bottom edge of the monitor, in physical pixels.
const EDGE_PX: i32 = 2;
/// How far around the dock the mouse still counts as "on" it, in logical pixels.
const KEEP_MARGIN_LOGICAL: f64 = 24.0;

fn cursor() -> Option<POINT> {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer for the duration of the call.
    unsafe { GetCursorPos(&mut point).ok()? };
    Some(point)
}

fn left_button_down() -> bool {
    // SAFETY: a plain read of the state of one key; the high bit tells it is pressed.
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 }
}

fn contains(rect: &RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

/// Starts the watcher thread (runs for the whole life of the app).
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        // Since when the mouse is away from each revealed dock.
        let mut away: HashMap<String, Instant> = HashMap::new();
        loop {
            std::thread::sleep(POLL);
            let labels = bars::auto_hide_labels(&app);
            if labels.is_empty() {
                away.clear();
                continue;
            }
            let Some(point) = cursor() else { continue };
            for label in labels {
                let Some(geometry) = bars::geometry(&app, &label) else {
                    continue;
                };
                let revealed = bars::is_revealed(&app, &label);

                // Never over a video or a game in full screen, unless its Start screen is up.
                if fullscreen::is_covered(&label) && !popups::is_open_for(&app, &label) {
                    if revealed {
                        bars::conceal(&app, &label, false);
                    }
                    away.remove(&label);
                    continue;
                }

                if !revealed {
                    let monitor = geometry.monitor;
                    let at_edge = point.x >= monitor.left
                        && point.x < monitor.right
                        && point.y >= monitor.bottom - EDGE_PX
                        && point.y < monitor.bottom;
                    // Not while dragging something: a window pushed against the edge must not
                    // pop the dock up.
                    if at_edge && !left_button_down() {
                        bars::reveal(&app, &label);
                        away.remove(&label);
                    }
                    continue;
                }

                // Revealed: it stays while the mouse is on it, near it, or on its popup.
                let margin = (KEEP_MARGIN_LOGICAL * geometry.scale).round() as i32;
                let zone = RECT {
                    left: geometry.rect.left - margin,
                    top: geometry.rect.top - margin,
                    right: geometry.rect.right + margin,
                    bottom: geometry.monitor.bottom,
                };
                if contains(&zone, point)
                    || widgets::holds_dock(&app, &label, point)
                    || popups::is_open_for(&app, &label)
                    || bars::is_dragging(&label)
                {
                    away.remove(&label);
                } else if away
                    .entry(label.clone())
                    .or_insert_with(Instant::now)
                    .elapsed()
                    >= HIDE_DELAY
                {
                    away.remove(&label);
                    bars::conceal(&app, &label, true);
                }
            }
        }
    });
}
