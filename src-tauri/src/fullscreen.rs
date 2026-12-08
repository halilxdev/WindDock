//! Hides the bar of a monitor (and its widgets, and its sidebar) while a window covers that whole
//! monitor (a video in full screen, a game...), and shows it again afterwards.
//!
//! A short polling loop is enough here: it only reads the foreground window.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, WS_CAPTION,
};

use crate::{appbar, bars, popups, sidebar};

const POLL: Duration = Duration::from_millis(250);

/// Labels of the bars hidden because a window covers their monitor.
static COVERED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Whether a full-screen window covers the monitor of the bar `label`: a hidden dock must not
/// appear over a video.
pub fn is_covered(label: &str) -> bool {
    COVERED
        .lock()
        .map(|covered| covered.iter().any(|other| other == label))
        .unwrap_or(false)
}

fn set_covered(label: &str, covered: bool) {
    if let Ok(mut list) = COVERED.lock() {
        list.retain(|other| other != label);
        if covered {
            list.push(label.to_string());
        }
    }
}

/// Classes of the desktop and of the native taskbar: they cover a monitor but are not
/// "full screen" in the sense we care about.
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// The foreground window as `(rect, is_ours)`, if there is a relevant one.
fn foreground() -> Option<(RECT, bool)> {
    // SAFETY: plain reads on the foreground window; every out-pointer outlives its call.
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let mut process = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        if process == GetCurrentProcessId() {
            return Some((RECT::default(), true));
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..len.min(class.len())]);
        if SHELL_CLASSES.contains(&class.as_str()) {
            return None;
        }
        let zoomed = IsZoomed(hwnd).as_bool();
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if !is_full_screen_style(zoomed, style) {
            return None;
        }
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        Some((rect, false))
    }
}

/// Whether a window that covers its monitor is in full screen, from its state and its style.
/// A maximised window with its title bar (a browser filling the screen) is not: with the native
/// taskbar and the dock hidden it covers the whole monitor too, yet the dock must still come up
/// at the bottom edge. A video put in full screen from a maximised browser stays "maximised"
/// for Windows (Chrome, Edge and Firefox only take the title bar off), so the title bar decides.
fn is_full_screen_style(zoomed: bool, style: u32) -> bool {
    !zoomed || style & WS_CAPTION.0 != WS_CAPTION.0
}

fn covers(window: &RECT, monitor: &RECT) -> bool {
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}

/// Starts the watcher thread (runs for the whole life of the app).
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut hidden: HashSet<String> = HashSet::new();
        loop {
            std::thread::sleep(POLL);
            let current = foreground();
            // One of our own windows (a bar, the popup) is in front: keep things as they are.
            if matches!(current, Some((_, true))) {
                continue;
            }
            let rect = current.map(|(rect, _)| rect);
            for (label, window) in app.webview_windows() {
                if sidebar::is_sidebar(&label) {
                    let Some(monitor) = sidebar::monitor_of(&app, &label) else {
                        continue;
                    };
                    let fullscreen = rect.is_some_and(|rect| covers(&rect, &monitor));
                    if fullscreen && hidden.insert(label.clone()) {
                        set_covered(&label, true);
                        let _ = app.run_on_main_thread(move || {
                            if let Ok(hwnd) = window.hwnd() {
                                appbar::hide_window(hwnd);
                            }
                        });
                    } else if !fullscreen && hidden.remove(&label) {
                        set_covered(&label, false);
                        let target = app.clone();
                        let _ = app.run_on_main_thread(move || sidebar::place(&target, &label));
                    }
                    continue;
                }
                if !bars::is_bar(&label) {
                    continue;
                }
                let Some(geometry) = bars::geometry(&app, &label) else {
                    continue;
                };
                let fullscreen = rect.is_some_and(|rect| covers(&rect, &geometry.monitor));
                if fullscreen {
                    hidden.insert(label.clone());
                    set_covered(&label, true);
                    if bars::is_auto_hide(&app, &label) {
                        bars::conceal(&app, &label, false);
                    }
                    let target = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        let _ = popups::hide(&target);
                        if let Ok(hwnd) = window.hwnd() {
                            appbar::hide_window(hwnd);
                        }
                        crate::widgets::follow_dock(&target, window.label(), false);
                    });
                } else if hidden.remove(&label) {
                    set_covered(&label, false);
                    // A hidden dock stays hidden until the mouse touches the bottom edge.
                    if bars::is_auto_hide(&app, &label) {
                        continue;
                    }
                    let target = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        if let Some(window) = target.get_webview_window(&label) {
                            let _ = bars::show_bar(&target, &window);
                        }
                    });
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Styles of a browser window: with its frame, and in full screen (frame taken off).
    const FRAMED: u32 = 0x16CF_0000;
    const FULL_SCREEN: u32 = 0x1600_0000;

    #[test]
    fn a_video_in_full_screen_from_a_maximised_browser_hides_the_dock() {
        assert!(is_full_screen_style(true, FULL_SCREEN));
        assert!(is_full_screen_style(false, FULL_SCREEN));
        // F11 or a game from a window that was not maximised.
        assert!(is_full_screen_style(false, FRAMED));
    }

    #[test]
    fn a_maximised_window_with_its_title_bar_is_not_full_screen() {
        assert!(!is_full_screen_style(true, FRAMED));
    }
}
