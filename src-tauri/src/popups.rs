//! One floating popup window shared by every bar: menus, lists and panels that open
//! above a bar button. The window is created hidden at start-up and reused; its content
//! (React) is chosen by the `kind` of the request.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::RECT;

use crate::bars::{self, BarGeometry, Placement};
use crate::sidebar::{self, Edge};
use crate::{appbar, backdrop, popup_guard, widgets};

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
    /// Label of the bar that opened the current popup, and the popup's horizontal anchor, so
    /// that the popup can switch to another content in the same place.
    origin: Mutex<Option<(String, f64)>>,
}

impl PopupState {
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

/// Creates the hidden popup window. Must run on the main thread (start-up).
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
    mut request: PopupRequest,
    state: tauri::State<'_, PopupState>,
) -> Result<(), String> {
    request.anchor_x = bars::dock_x(request.anchor_x);
    show(&app, &window, request, &state, false).map_err(|err| format!("{err:#}"))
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
        let hwnd = popup.hwnd()?;
        appbar::hide_window(hwnd);
        appbar::give_back_foreground(hwnd, crate::window_tracker::foreground_app());
        // The page drops its panel: unseen, it would go on polling and taking pictures.
        popup.emit_to(LABEL, "popup-closed", ())?;
    }
    Ok(())
}

/// Whether a popup opened from the bar `label` is on screen (a hidden dock stays while its
/// popup is open).
pub fn is_open_for(app: &AppHandle, label: &str) -> bool {
    let state = app.state::<PopupState>();
    let from_bar = state
        .origin
        .lock()
        .ok()
        .and_then(|origin| origin.as_ref().map(|(bar, _)| bar == label))
        .unwrap_or(false);
    let open = state
        .content
        .lock()
        .map(|content| content.is_some())
        .unwrap_or(false);
    from_bar
        && open
        && app
            .get_webview_window(LABEL)
            .is_some_and(|popup| popup.is_visible().unwrap_or(false))
}

/// Hides the popup only if it is still the one opened as `generation`.
pub fn hide_if(app: &AppHandle, generation: u64) -> Result<()> {
    if app.state::<PopupState>().generation() != generation {
        return Ok(());
    }
    hide(app)
}

/// A popup opened from a sidebar: beside the column, on its inner side, its bottom level with the
/// column's (the page pins its panel to the bottom of the window), inside the monitor.
fn beside_column(
    geometry: &BarGeometry,
    edge: Edge,
    width: i32,
    height: i32,
    gap: i32,
    margin: i32,
) -> RECT {
    let left = match edge {
        Edge::Left => geometry.rect.right + gap,
        Edge::Right => geometry.rect.left - gap - width,
    };
    let bottom = geometry
        .rect
        .bottom
        .max(geometry.monitor.top + margin + height)
        .min(geometry.monitor.bottom - margin);
    RECT {
        left,
        top: bottom - height,
        right: left + width,
        bottom,
    }
}

/// Opens the popup above `bar`, or over the bar's whole monitor when `full_screen` (the Start
/// screen).
fn show(
    app: &AppHandle,
    bar: &WebviewWindow,
    request: PopupRequest,
    state: &PopupState,
    full_screen: bool,
) -> Result<()> {
    let popup = app
        .get_webview_window(LABEL)
        .context("the popup window does not exist")?;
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

    // `bar` may also be a widget: its popup is anchored to it and belongs to its dock. From a
    // sidebar, it opens beside the column.
    let beside = sidebar::geometry(app, bar.label());
    let edge = beside.as_ref().map(|(_, edge)| *edge);
    let (geometry, owner) = bars::geometry(app, bar.label())
        .map(|geometry| (geometry, bar.label().to_string()))
        .or_else(|| widgets::geometry(app, bar))
        .or_else(|| beside.map(|(geometry, _)| (geometry, bar.label().to_string())))
        .context("unknown bar geometry")?;
    let scale = geometry.scale;
    let width = (request.width * scale).round() as i32;
    let height = (request.height * scale).round() as i32;
    let edge_px = (EDGE_LOGICAL * scale).round() as i32;
    let gap = (GAP_LOGICAL * scale).round() as i32;
    let centre = geometry.rect.left + (request.anchor_x * scale).round() as i32;
    let min_left = geometry.monitor.left + edge_px;
    let max_left = (geometry.monitor.right - edge_px - width).max(min_left);
    let left = (centre - width / 2).clamp(min_left, max_left);
    let bottom = geometry.rect.top - gap;
    let placement = Placement {
        rect: if full_screen {
            geometry.monitor
        } else if let Some(edge) = edge {
            beside_column(&geometry, edge, width, height, gap, edge_px)
        } else {
            RECT {
                left,
                top: bottom - height,
                right: left + width,
                bottom,
            }
        },
    };

    if let Ok(mut origin) = state.origin.lock() {
        *origin = Some((owner, request.anchor_x));
    }
    let content = PopupContent {
        key: request.key,
        kind: request.kind,
        monitor_id: geometry.monitor_id,
        payload: request.payload,
    };
    *state
        .content
        .lock()
        .map_err(|_| anyhow!("popup state poisoned"))? = Some(content.clone());

    let hwnd = popup.hwnd()?;
    // The blur is only for the full-screen Start screen (a rectangle): a small rounded popup
    // would show it as a square around its corners.
    if !full_screen {
        let _ = backdrop::set_blur(hwnd, false, false);
    }
    // Placed twice for the DPI change when the popup moves between monitors.
    appbar::place_window(hwnd, placement, true)?;
    appbar::place_window(hwnd, placement, true)?;
    if full_screen && let Err(err) = backdrop::set_blur(hwnd, true, crate::theme::look().light) {
        crate::log_error!("no blur behind the Start screen: {err:#}");
    }
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    popup_guard::start(
        app,
        hwnd,
        generation,
        full_screen.then(|| bar.label().to_string()),
    );
    popup.emit_to(LABEL, "popup-open", &content)?;
    // The dock stays visible and usable over the Start screen.
    if full_screen {
        bars::show_over_start(app, bar.label());
    }
    let dock = full_screen.then(|| bar.label().to_string());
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
                if let Ok(hwnd) = popup.hwnd() {
                    appbar::force_foreground(hwnd);
                }
            }
            // Taking the focus put the popup in front: the dock goes back over it.
            if let Some(dock) = dock {
                bars::raise(&target, &dock);
            }
        });
    });
    Ok(())
}

/// Size of the Start and Search popups, in logical pixels.
const START_SIZE: (f64, f64) = (280.0, 276.0);
const SEARCH_SIZE: (f64, f64) = (400.0, 500.0);

/// Opens `kind` on `bar`: `start` is the full-screen Start screen over the bar's monitor;
/// `search` a popup with its left edge on the left edge of the dock (the bar window is the
/// dock): the centre of the popup is half its width from there.
fn open_kind(
    app: &AppHandle,
    bar: &WebviewWindow,
    kind: &str,
    payload: serde_json::Value,
    state: &PopupState,
) -> Result<()> {
    let (width, height) = if kind == "search" {
        SEARCH_SIZE
    } else {
        START_SIZE
    };
    let request = PopupRequest {
        key: kind.to_string(),
        kind: kind.to_string(),
        anchor_x: width / 2.0,
        width,
        height,
        payload,
    };
    show(app, bar, request, state, kind == "start")
}

/// What the Start screen needs from its bar: the pinned apps and the order of the dock.
fn start_payload(app: &AppHandle, bar: &WebviewWindow) -> serde_json::Value {
    let (pinned, app_order) = bars::pinned_apps(app, bar.label());
    // Height taken by the dock at the bottom of the monitor, in logical pixels: the Start
    // screen keeps its content above it.
    let dock_space = bars::geometry(app, bar.label()).map_or(0.0, |geometry| {
        f64::from(geometry.monitor.bottom - geometry.rect.top) / geometry.scale
    });
    serde_json::json!({ "pinned": pinned, "app_order": app_order, "dock_space": dock_space })
}

/// The Start button of a bar.
#[tauri::command]
pub fn open_start(
    app: AppHandle,
    window: WebviewWindow,
    state: tauri::State<'_, PopupState>,
) -> Result<(), String> {
    open_kind(&app, &window, "start", start_payload(&app, &window), &state)
        .map_err(|err| format!("{err:#}"))
}

/// The Search button of a bar.
#[tauri::command]
pub fn open_search(
    app: AppHandle,
    window: WebviewWindow,
    state: tauri::State<'_, PopupState>,
) -> Result<(), String> {
    open_kind(
        &app,
        &window,
        "search",
        serde_json::json!({ "query": "" }),
        &state,
    )
    .map_err(|err| format!("{err:#}"))
}

/// Typing in the Start popup switches it to Search, in the same place, starting with `query`.
#[tauri::command]
pub fn popup_switch(
    app: AppHandle,
    kind: String,
    query: String,
    state: tauri::State<'_, PopupState>,
) -> Result<(), String> {
    let label = state
        .origin
        .lock()
        .map_err(|_| "popup state poisoned".to_string())?
        .as_ref()
        .map(|(label, _)| label.clone())
        .ok_or("no popup is open")?;
    let bar = app.get_webview_window(&label).ok_or("the bar is gone")?;
    open_kind(
        &app,
        &bar,
        &kind,
        serde_json::json!({ "query": query }),
        &state,
    )
    .map_err(|err| format!("{err:#}"))
}

/// The Windows key (see `keyhook.rs`): opens the Start popup on the bar of the monitor the
/// mouse is on, or closes it.
pub fn open_start_from_keyboard(app: &AppHandle) {
    let Some(label) = bars::bar_under_cursor(app) else {
        return;
    };
    let Some(bar) = app.get_webview_window(&label) else {
        return;
    };
    let state = app.state::<PopupState>();
    if let Err(err) = open_kind(app, &bar, "start", start_payload(app, &bar), &state) {
        crate::log_error!("cannot open the Start popup: {err:#}");
    }
}
