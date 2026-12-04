//! Monitor enumeration (position, size, DPI, orientation) and hot-plug detection.

use std::sync::OnceLock;

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_DISPLAYCHANGE, WNDCLASSW,
};
use windows::core::w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    Landscape,
    Portrait,
}

/// One physical monitor. Coordinates and sizes are in physical pixels.
#[derive(Debug, Clone)]
pub struct MonitorInfo {
    /// Stable identifier used in the config and in window labels (e.g. `display1`).
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub orientation: Orientation,
}

/// Window labels only allow letters, digits, `-` and `_`: keep those, lowercased.
fn sanitize_id(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase()
}

pub fn list(app: &AppHandle) -> Result<Vec<MonitorInfo>> {
    let monitors = app
        .available_monitors()
        .context("cannot enumerate monitors")?;
    Ok(monitors
        .iter()
        .enumerate()
        .map(|(index, m)| {
            let size = m.size();
            let id = m
                .name()
                .map(|n| sanitize_id(n))
                .filter(|id| !id.is_empty())
                .unwrap_or_else(|| format!("monitor{index}"));
            MonitorInfo {
                id,
                x: m.position().x,
                y: m.position().y,
                width: size.width,
                height: size.height,
                scale_factor: m.scale_factor(),
                orientation: if size.height > size.width {
                    Orientation::Portrait
                } else {
                    Orientation::Landscape
                },
            }
        })
        .collect())
}

/// The main monitor: the one at the origin of the desktop (Windows puts the primary monitor
/// there), otherwise the first of the list.
pub fn primary_id(monitors: &[MonitorInfo]) -> Option<String> {
    monitors
        .iter()
        .find(|monitor| monitor.x == 0 && monitor.y == 0)
        .or_else(|| monitors.first())
        .map(|monitor| monitor.id.clone())
}

type DisplayChangeCallback = Box<dyn Fn() + Send + Sync>;
static ON_DISPLAY_CHANGE: OnceLock<DisplayChangeCallback> = OnceLock::new();

unsafe extern "system" fn watcher_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_DISPLAYCHANGE
        && let Some(callback) = ON_DISPLAY_CHANGE.get()
    {
        callback();
    }
    // SAFETY: forwards the untouched message parameters we just received.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Calls `on_change` whenever Windows reports a display change (plug, unplug,
/// resolution, DPI). Must be called from the thread that runs the event loop.
///
/// WM_DISPLAYCHANGE is only broadcast to top-level windows, hence a hidden one.
pub fn watch_display_changes(on_change: impl Fn() + Send + Sync + 'static) -> Result<()> {
    if ON_DISPLAY_CHANGE.set(Box::new(on_change)).is_err() {
        anyhow::bail!("display change watcher already installed");
    }

    // SAFETY: plain Win32 window-class registration and window creation. The class name
    // is a static string, the window procedure has the required signature, and the
    // window is never shown.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(watcher_proc),
            hInstance: instance.into(),
            lpszClassName: w!("WindDockDisplayWatcher"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            anyhow::bail!("cannot register the display watcher window class");
        }
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("WindDockDisplayWatcher"),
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
    }
    Ok(())
}
