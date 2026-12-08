//! The preview that comes up over a dock app when the mouse rests on it: a live thumbnail of
//! each of the app's windows (captured by `shots.rs`), a click on one brings it forward.
//!
//! It is a window of its own, never active (it must not take the focus away from the work the
//! user is doing), shown above the dock button and hidden again as soon as the mouse leaves
//! both the button and the preview. A short-lived thread watches the cursor for that, like
//! `popup_guard.rs` does for the popups.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

use crate::bars::{self, Placement};
use crate::{appbar, popups};

pub const LABEL: &str = "hover-preview";
/// Free space between the dock and the preview, and between the preview and the monitor edge
/// (logical pixels).
const GAP_LOGICAL: f64 = 10.0;
const EDGE_LOGICAL: f64 = 8.0;
const POLL: Duration = Duration::from_millis(30);
/// The mouse may leave the button and the preview for this long (crossing the gap between
/// them) before the preview closes.
const LEAVE_DELAY: Duration = Duration::from_millis(220);

/// What a dock app asks for. Mirrored by `HoverRequest` in `src/types.ts`.
#[derive(Debug, Deserialize)]
pub struct HoverRequest {
    /// The app (the same key as the dock buttons): the page lists its windows.
    pub key: String,
    /// Horizontal centre and width of the hovered button, in CSS pixels from the left of its
    /// bar.
    pub anchor_x: f64,
    pub button_width: f64,
    /// Size of the preview, in logical pixels.
    pub width: f64,
    pub height: f64,
    /// An app with no window: its name is shown instead of pictures.
    pub name: Option<String>,
}

/// What the preview's page shows. Mirrored by `HoverContent` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct HoverContent {
    pub key: String,
    pub monitor_id: String,
    pub name: Option<String>,
}

#[derive(Default)]
pub struct HoverState {
    content: Mutex<Option<HoverContent>>,
    /// Changes at every open and close: tells the cursor watcher it is out of date.
    generation: AtomicU64,
}

/// Creates the hidden window. Must run on the main thread (start-up).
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
        .context("cannot create the hover preview window")?;
    let hwnd = window.hwnd()?;
    appbar::strip_frame(hwnd);
    appbar::guard_frame(hwnd);
    // Never takes the focus from the window the user is working in.
    appbar::make_non_activating(hwnd);
    Ok(())
}

/// The page asks what to show when it starts (events only cover later opens).
#[tauri::command]
pub fn hover_request(state: tauri::State<'_, HoverState>) -> Option<HoverContent> {
    state.content.lock().ok()?.clone()
}

#[tauri::command]
pub fn show_hover_preview(
    app: AppHandle,
    window: WebviewWindow,
    mut request: HoverRequest,
    state: tauri::State<'_, HoverState>,
) -> Result<(), String> {
    request.anchor_x = bars::dock_x(request.anchor_x);
    show(&app, &window, &request, &state).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
pub fn hide_hover_preview(app: AppHandle) {
    hide(&app);
}

fn is_down(key: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY) -> bool {
    // SAFETY: GetAsyncKeyState only reads the keyboard / mouse state; the high bit of the
    // result is set while the key is down.
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn any_button_down() -> bool {
    is_down(VK_LBUTTON) || is_down(VK_RBUTTON) || is_down(VK_MBUTTON)
}

fn cursor() -> Option<POINT> {
    let mut point = POINT::default();
    // SAFETY: the out-pointer is valid for the call.
    unsafe { GetCursorPos(&mut point) }.ok().map(|()| point)
}

fn window_rect(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    // SAFETY: the out-pointer is valid for the call; a window that is gone makes it fail.
    unsafe { GetWindowRect(hwnd, &mut rect) }
        .ok()
        .map(|()| rect)
}

fn contains(rect: &RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

fn show(
    app: &AppHandle,
    bar: &WebviewWindow,
    request: &HoverRequest,
    state: &HoverState,
) -> Result<()> {
    // Not over a popup, and not while a button is held (a drag, a click in progress).
    if popups::is_open_for(app, bar.label()) || any_button_down() {
        return Ok(());
    }
    let window = app
        .get_webview_window(LABEL)
        .context("the hover preview window does not exist")?;
    let same = state
        .content
        .lock()
        .map_err(|_| anyhow!("hover state poisoned"))?
        .as_ref()
        // Same label too: the volume's changes while the wheel turns.
        .is_some_and(|content| content.key == request.key && content.name == request.name);
    if same && window.is_visible().unwrap_or(false) {
        return Ok(());
    }

    let geometry = bars::geometry(app, bar.label()).context("unknown bar geometry")?;
    let scale = geometry.scale;
    let width = (request.width * scale).round() as i32;
    let height = (request.height * scale).round() as i32;
    let edge = (EDGE_LOGICAL * scale).round() as i32;
    let gap = (GAP_LOGICAL * scale).round() as i32;
    let centre = geometry.rect.left + (request.anchor_x * scale).round() as i32;
    let half_button = (request.button_width * scale / 2.0).round() as i32;
    let button = RECT {
        left: centre - half_button,
        top: geometry.rect.top,
        right: centre + half_button,
        bottom: geometry.rect.bottom,
    };
    let min_left = geometry.monitor.left + edge;
    let max_left = (geometry.monitor.right - edge - width).max(min_left);
    let left = (centre - width / 2).clamp(min_left, max_left);
    let bottom = geometry.rect.top - gap;
    let placement = Placement {
        rect: RECT {
            left,
            top: bottom - height,
            right: left + width,
            bottom,
        },
    };

    let content = HoverContent {
        key: request.key.clone(),
        monitor_id: geometry.monitor_id,
        name: request.name.clone(),
    };
    *state
        .content
        .lock()
        .map_err(|_| anyhow!("hover state poisoned"))? = Some(content.clone());

    let hwnd = window.hwnd()?;
    // Placed twice for the DPI change when the preview moves between monitors.
    appbar::place_window(hwnd, placement, true)?;
    appbar::place_window(hwnd, placement, true)?;
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    window.emit_to(LABEL, "hover-open", &content)?;
    watch(app.clone(), hwnd, generation, button);
    Ok(())
}

pub fn hide(app: &AppHandle) {
    let state = app.state::<HoverState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut content) = state.content.lock() {
        *content = None;
    }
    if let Some(window) = app.get_webview_window(LABEL)
        && let Ok(hwnd) = window.hwnd()
    {
        appbar::hide_window(hwnd);
        // The page forgets its windows: unseen, it would go on taking their pictures.
        let _ = window.emit_to(LABEL, "hover-closed", ());
    }
}

/// Closes the preview once the mouse has left the button and the preview (or a click lands
/// anywhere but on the preview). Ends by itself when the preview closes or changes.
fn watch(app: AppHandle, hwnd: HWND, generation: u64, button: RECT) {
    // A raw window handle is not `Send`: pass it as a number and rebuild it in the thread.
    let raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let hwnd = HWND(raw as *mut c_void);
        let mut outside_since: Option<Instant> = None;
        loop {
            std::thread::sleep(POLL);
            if app.state::<HoverState>().generation.load(Ordering::SeqCst) != generation {
                return;
            }
            let (Some(point), Some(preview)) = (cursor(), window_rect(hwnd)) else {
                continue;
            };
            // The strip between the preview and the button belongs to both.
            let bridge = RECT {
                left: button.left.min(preview.left),
                top: preview.bottom,
                right: button.right.max(preview.right),
                bottom: button.top,
            };
            let over_preview = contains(&preview, point);
            if any_button_down() && !over_preview {
                hide(&app);
                return;
            }
            if over_preview || contains(&button, point) || contains(&bridge, point) {
                outside_since = None;
            } else if outside_since.get_or_insert_with(Instant::now).elapsed() > LEAVE_DELAY {
                hide(&app);
                return;
            }
        }
    });
}
