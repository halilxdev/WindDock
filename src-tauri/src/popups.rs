//! One floating popup window shared by every bar: menus, lists and panels that open
//! above a bar button. The window is created hidden at start-up and reused; its content
//! (React) is chosen by the `kind` of the request.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::RECT;

use crate::bars::{self, Placement};
use crate::{appbar, popup_guard};

const LABEL: &str = "popup";
/// Free space between a bar and the popup above it (logical pixels).
const GAP_LOGICAL: f64 = 10.0;
/// Free space kept between a popup and the edge of the monitor (logical pixels).
const EDGE_LOGICAL: f64 = 8.0;

/// What a bar button asks for. Mirrored by `PopupRequest` in `src/types.ts`.
#[derive(Debug, Clone, Deserialize)]
pub struct PopupRequest {
    /// Identifies this popup: asking again for the same key closes it.
    pub key: String,
    /// Which content to show (`app-menu`, `apps-overflow`...).
    pub kind: String,
    /// Horizontal centre of the clicked button, in CSS pixels from the left of its bar.
    pub anchor_x: f64,
    /// Size of the popup, in logical pixels.
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub payload: serde_json::Value,
}

/// What the popup's frontend renders. Mirrored by `PopupContent` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct PopupContent {
    pub key: String,
    pub kind: String,
    pub monitor_id: String,
    pub payload: serde_json::Value,
}

#[derive(Default)]
pub struct PopupState {
    content: Mutex<Option<PopupContent>>,
    /// Key and time of the last hide: a click on the button that opened the popup first
    /// takes the focus away (hiding it), and must not open it again.
    last_hide: Mutex<Option<(String, Instant)>>,
    /// Changes at every open and close: tells the click-away watcher it is out of date.
    generation: AtomicU64,
}

impl PopupState {
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

/// Creates the hidden popup window. Must run on the main thread (start-up).
pub fn create(app: &AppHandle) -> Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()
        .context("cannot create the popup window")?;
    let hwnd = window.hwnd()?;
    appbar::strip_frame(hwnd);
    appbar::guard_frame(hwnd);
    Ok(())
}

pub fn is_popup(label: &str) -> bool {
    label == LABEL
}

/// The popup's frontend asks what to show when it starts (events only cover later opens).
#[tauri::command]
pub fn popup_request(state: tauri::State<'_, PopupState>) -> Option<PopupContent> {
    state.content.lock().ok()?.clone()
}

#[tauri::command]
pub fn toggle_popup(
    app: AppHandle,
    window: WebviewWindow,
    request: PopupRequest,
    state: tauri::State<'_, PopupState>,
) -> Result<(), String> {
    show(&app, &window, request, &state).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
pub fn hide_popup(app: AppHandle) -> Result<(), String> {
    hide(&app).map_err(|err| format!("{err:#}"))
}

pub fn hide(app: &AppHandle) -> Result<()> {
    let state = app.state::<PopupState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut content) = state.content.lock() {
        if let (Some(old), Ok(mut last)) = (content.as_ref(), state.last_hide.lock()) {
            *last = Some((old.key.clone(), Instant::now()));
        }
        *content = None;
    }
    if let Some(popup) = app.get_webview_window(LABEL) {
        appbar::hide_window(popup.hwnd()?);
    }
    Ok(())
}

/// Hides the popup only if it is still the one opened as `generation`.
pub fn hide_if(app: &AppHandle, generation: u64) -> Result<()> {
    if app.state::<PopupState>().generation() != generation {
        return Ok(());
    }
    hide(app)
}

fn show(app: &AppHandle, bar: &WebviewWindow, request: PopupRequest, state: &PopupState) -> Result<()> {
    let popup = app.get_webview_window(LABEL).context("the popup window does not exist")?;
    let same = state
        .content
        .lock()
        .map_err(|_| anyhow!("popup state poisoned"))?
        .as_ref()
        .is_some_and(|content| content.key == request.key);
    if same && popup.is_visible().unwrap_or(false) {
        return hide(app);
    }

    // The click that just closed this popup (by taking the focus) must not reopen it.
    let just_closed = state
        .last_hide
        .lock()
        .map_err(|_| anyhow!("popup state poisoned"))?
        .as_ref()
        .is_some_and(|(key, at)| *key == request.key && at.elapsed() < Duration::from_millis(400));
    if just_closed {
        return Ok(());
    }

    let geometry = bars::geometry(app, bar.label()).context("unknown bar geometry")?;
    let scale = geometry.scale;
    let width = (request.width * scale).round() as i32;
    let height = (request.height * scale).round() as i32;
    let edge = (EDGE_LOGICAL * scale).round() as i32;
    let gap = (GAP_LOGICAL * scale).round() as i32;
    let centre = geometry.rect.left + (request.anchor_x * scale).round() as i32;
    let min_left = geometry.monitor.left + edge;
    let max_left = (geometry.monitor.right - edge - width).max(min_left);
    let left = (centre - width / 2).clamp(min_left, max_left);
    let bottom = geometry.rect.top - gap;
    let placement = Placement {
        rect: RECT { left, top: bottom - height, right: left + width, bottom },
        radius: bars::radius_physical(scale),
    };

    let content = PopupContent {
        key: request.key,
        kind: request.kind,
        monitor_id: geometry.monitor_id,
        payload: request.payload,
    };
    *state.content.lock().map_err(|_| anyhow!("popup state poisoned"))? = Some(content.clone());

    let hwnd = popup.hwnd()?;
    // Placed twice for the DPI change when the popup moves between monitors.
    appbar::place_window(hwnd, placement)?;
    appbar::place_window(hwnd, placement)?;
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    popup_guard::start(app, hwnd, generation);
    popup.emit_to(LABEL, "popup-open", &content)?;
    // The clicked bar takes the focus when the mouse button is released, which is after
    // this command runs: ask for the focus a moment later so that the popup keeps it (it
    // needs it for Escape and for closing when the user clicks elsewhere).
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        let target = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if let Some(popup) = target.get_webview_window(LABEL) {
                let _ = popup.set_focus();
            }
        });
    });
    Ok(())
}
