//! Widgets: a small glass window apart from the dock but on its line (same height, same
//! bottom), so it stays in the strip the dock reserves and never covers a maximised window.
//! It sticks to a side of the dock by default (and follows it), or is dragged sideways to a
//! free place; it snaps back to the dock when dropped near it. Remembered per monitor.
//!
//! One window per monitor, labelled `widget-panel-<monitor_id>`, holds the widgets turned on
//! (weather, system, focus timer). For now only the main monitor has widgets (it is the
//! landscape one). The window shows and hides with the dock of its monitor (hidden dock,
//! full-screen window).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::Result;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::{POINT, RECT};

use crate::appbar;
use crate::bars::{self, BarGeometry, Placement};
use crate::config::{Config, Place, TimerWidget, WidgetAnchor, WidgetsConfig};
use crate::monitors::{MonitorInfo, Orientation};

const PREFIX: &str = "widget-panel-";
/// Free space kept between a widget and the sides of its monitor, in logical pixels.
const SIDE_MARGIN_LOGICAL: f64 = 24.0;
/// Width before the page has measured its content, in logical pixels.
const INITIAL_WIDTH_LOGICAL: f64 = 160.0;
/// On a monitor narrower than this (logical pixels, e.g. 1080p at 150%), a widget shows only the
/// essential, so that it fits beside the dock; each further widget raises the bar by the second.
const COMPACT_BELOW_LOGICAL: f64 = 1440.0;
const COMPACT_PER_EXTRA_LOGICAL: f64 = 200.0;
/// Space between the dock and a widget stuck to it, in logical pixels.
const DOCK_GAP_LOGICAL: f64 = 22.0;
/// How close to a side of the dock (logical pixels) a dragged widget sticks to it.
const MAGNET_LOGICAL: f64 = 40.0;
/// Spring of a dragged widget that follows the pointer (angular frequency, 1/s; no bounce).
const FOLLOW_OMEGA: f64 = 42.0;
/// Spring of a widget that sticks to the dock: a little slower, with a small bounce.
const STICK_OMEGA: f64 = 24.0;
const STICK_DAMPING: f64 = 0.7;
/// Upper bound of the end of the motion after the button is released, in milliseconds.
const SETTLE_MAX_MS: u64 = 700;
/// Interval between two frames of a drag, in milliseconds.
const DRAG_FRAME_MS: u64 = 8;

/// What a widget's page needs. Mirrored by `WidgetContext` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct WidgetContext {
    pub monitor_id: String,
    /// The way the monitor stands: the widget takes the sizes of the dock there.
    pub orientation: Orientation,
    /// Which widgets the window holds.
    pub weather: bool,
    pub system: bool,
    pub batteries: bool,
    pub timer: Option<TimerWidget>,
    /// The city of the weather widget, `None` until the user picks one.
    pub place: Option<Place>,
    /// The dock of the monitor is a hidden dock: the widget appears and leaves with it, with
    /// the same animation (`dock-visible` events).
    pub auto_hide: bool,
    /// Narrow monitor: show only the essential.
    pub compact: bool,
}

#[derive(Debug, Clone)]
struct Item {
    monitor: MonitorInfo,
    /// Label of the dock this widget sits next to.
    bar: String,
    /// Stuck to a side of the dock, or free at `x`.
    anchor: WidgetAnchor,
    /// Left edge of a free widget, logical pixels from the left of the monitor.
    x: Option<f64>,
    /// Content width reported by the page, logical pixels.
    width: f64,
    /// Whether the dock of the monitor is on screen (the widget follows it).
    visible: bool,
    context: WidgetContext,
}

#[derive(Default)]
pub struct WidgetsState {
    items: Mutex<HashMap<String, Item>>,
}

fn item(app: &AppHandle, label: &str) -> Option<Item> {
    app.state::<WidgetsState>()
        .items
        .lock()
        .ok()?
        .get(label)
        .cloned()
}

/// Physical left edges the widget may take, and its size.
fn limits(item: &Item) -> (i32, i32, i32) {
    let scale = item.monitor.scale_factor;
    let margin = (SIDE_MARGIN_LOGICAL * scale).round() as i32;
    let width = ((item.width * scale).round() as i32).max(1);
    let left_min = item.monitor.x + margin;
    let left_max = (item.monitor.x + item.monitor.width as i32 - width - margin).max(left_min);
    (left_min, left_max, width)
}

/// The dock of the widget's monitor (physical pixels), `None` while it has none.
/// Read from the dock window itself, not from where it was asked to go: whatever moved it last
/// (a theme change, the shell, a drag), the widget lines up with the dock as it really is.
fn dock_rect(app: &AppHandle, item: &Item) -> Option<RECT> {
    visible_rect(
        &app.get_webview_window(&item.bar)?,
        item.monitor.scale_factor,
    )
}

/// What a dock or widget window shows (physical pixels): the window without its shadow room.
fn visible_rect(window: &WebviewWindow, scale: f64) -> Option<RECT> {
    let (position, size) = (window.outer_position().ok()?, window.outer_size().ok()?);
    let space = bars::shadow_space(scale);
    Some(RECT {
        left: position.x + space,
        top: position.y + space,
        right: position.x + size.width as i32 - space,
        bottom: position.y + size.height as i32 - space,
    })
}

/// Where a popup opened from the widget `window` goes (over it, as over a dock), and the dock
/// it belongs to, which stays on screen meanwhile.
pub fn geometry(app: &AppHandle, window: &WebviewWindow) -> Option<(BarGeometry, String)> {
    let item = item(app, window.label())?;
    let geometry = BarGeometry {
        rect: visible_rect(window, item.monitor.scale_factor)?,
        scale: item.monitor.scale_factor,
        monitor: bars::monitor_rect(&item.monitor),
        monitor_id: item.monitor.id,
    };
    Some((geometry, item.bar))
}

/// A widget of the dock `bar` is being dragged: the hidden dock must stay meanwhile.
static DRAGGING: AtomicBool = AtomicBool::new(false);

/// Labels of the widgets of the dock `bar`, only the `visible` ones if asked. The lock is
/// released on return: it must never be held while calling into a window, which off the main
/// thread waits for the main thread, itself possibly waiting for this lock (a deadlock).
fn labels_of(app: &AppHandle, bar: &str, visible: bool) -> Vec<String> {
    app.state::<WidgetsState>()
        .items
        .lock()
        .map(|items| {
            items
                .iter()
                .filter(|(_, item)| item.bar == bar && (item.visible || !visible))
                .map(|(label, _)| label.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// Puts the widgets of the dock `bar` above the other topmost windows.
pub fn raise(app: &AppHandle, bar: &str) {
    for label in labels_of(app, bar, false) {
        if let Some(hwnd) = app
            .get_webview_window(&label)
            .and_then(|window| window.hwnd().ok())
        {
            crate::appbar::raise_window(hwnd);
        }
    }
}

/// Whether a hidden dock must stay on screen for its widgets: the mouse is on one of them, or one
/// is being dragged. (Otherwise reaching for the widget would hide the dock, and the widget.)
pub fn holds_dock(app: &AppHandle, bar: &str, point: POINT) -> bool {
    if DRAGGING.load(Ordering::SeqCst) {
        return true;
    }
    labels_of(app, bar, true)
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .filter_map(|window| Some((window.outer_position().ok()?, window.outer_size().ok()?)))
        .any(|(position, size)| {
            point.x >= position.x
                && point.x < position.x + size.width as i32
                && point.y >= position.y
                && point.y < position.y + size.height as i32
        })
}

/// Tells the widgets of the dock `bar` to play their enter or exit animation, like the dock.
pub fn emit_visible(app: &AppHandle, bar: &str, visible: bool) {
    let labels: Vec<String> = match app.state::<WidgetsState>().items.lock() {
        Ok(items) => items
            .iter()
            .filter(|(_, item)| item.bar == bar)
            .map(|(label, _)| label.clone())
            .collect(),
        Err(_) => return,
    };
    for label in labels {
        let _ = app.emit_to(label.as_str(), "dock-visible", visible);
    }
}

/// The dock `bar` moved or changed size: its widgets go with it (shown or hidden as they were).
pub fn dock_moved(app: &AppHandle, bar: &str) {
    let labels: Vec<String> = match app.state::<WidgetsState>().items.lock() {
        Ok(items) => items
            .iter()
            .filter(|(_, item)| item.bar == bar)
            .map(|(label, _)| label.clone())
            .collect(),
        Err(_) => return,
    };
    for label in labels {
        place(app, &label);
    }
}

/// Physical left edges of the widget stuck just right and just left of the dock.
fn dock_spots(item: &Item, dock: RECT) -> (i32, i32) {
    let gap = (DOCK_GAP_LOGICAL * item.monitor.scale_factor).round() as i32;
    let (.., width) = limits(item);
    (dock.right + gap, dock.left - gap - width)
}

/// Room the widgets stuck to the dock `bar` need on its left and on its right (physical pixels,
/// the gap included). The dock stops there: further, a widget would hit the side of the monitor
/// and the dock would slide over it.
pub fn stuck_room(app: &AppHandle, bar: &str) -> (i32, i32) {
    let state = app.state::<WidgetsState>();
    let Ok(items) = state.items.lock() else {
        return (0, 0);
    };
    let mut room = (0, 0);
    for item in items.values().filter(|item| item.bar == bar) {
        let gap = (DOCK_GAP_LOGICAL * item.monitor.scale_factor).round() as i32;
        let need = gap + limits(item).2;
        match item.anchor {
            WidgetAnchor::Left => room.0 = need.max(room.0),
            WidgetAnchor::Right => room.1 = need.max(room.1),
            WidgetAnchor::Free => {}
        }
    }
    room
}

/// The widget rectangle with its left edge at `left` (clamped), on the dock line.
fn rect_at(item: &Item, dock: RECT, left: i32) -> RECT {
    let (left_min, left_max, width) = limits(item);
    let left = left.clamp(left_min, left_max);
    RECT {
        left,
        top: dock.top,
        right: left + width,
        bottom: dock.bottom,
    }
}

/// The physical left edge of the widget at its remembered place.
fn home_left(item: &Item, dock: RECT) -> i32 {
    let (right, left) = dock_spots(item, dock);
    match (item.anchor, item.x) {
        (WidgetAnchor::Left, _) => left,
        (WidgetAnchor::Free, Some(x)) => {
            // The dock may have grown under a free widget: pushed out to its nearest side.
            let wanted = item.monitor.x + (x * item.monitor.scale_factor).round() as i32;
            let (left_min, left_max, _) = limits(item);
            choose(
                wanted,
                right,
                left,
                WidgetAnchor::Free,
                0,
                (left_min, left_max),
            )
            .1
        }
        _ => right,
    }
}

/// Where a widget dragged to `wanted` (physical left edge) goes, given the places stuck right
/// and left of the dock: it sticks to a side within `magnet` (twice that once stuck, so it does
/// not flicker), never overlaps the dock (it is pushed to the nearest side), and stays free
/// further away. `within` is the range of left edges the widget may take on its monitor: a side
/// whose place falls outside is not offered, or the widget would come back over the dock.
fn choose(
    wanted: i32,
    right: i32,
    left: i32,
    anchor: WidgetAnchor,
    magnet: i32,
    within: (i32, i32),
) -> (WidgetAnchor, i32) {
    let wanted = wanted.clamp(within.0, within.1);
    let (right_fits, left_fits) = (right <= within.1, left >= within.0);
    let near =
        |spot: i32, stuck: bool| (wanted - spot).abs() <= if stuck { magnet * 2 } else { magnet };
    if right_fits && near(right, anchor == WidgetAnchor::Right) {
        (WidgetAnchor::Right, right)
    } else if left_fits && near(left, anchor == WidgetAnchor::Left) {
        (WidgetAnchor::Left, left)
    } else if wanted > left && wanted < right {
        let to_left = match (left_fits, right_fits) {
            (true, false) => true,
            (false, true) => false,
            _ => wanted - left < right - wanted,
        };
        if to_left {
            (WidgetAnchor::Left, left)
        } else {
            (WidgetAnchor::Right, right)
        }
    } else {
        (WidgetAnchor::Free, wanted)
    }
}

/// Shows the window of a widget whose visible rectangle is `rect`: the window is larger by the
/// shadow room on every side, like the dock's.
fn show_at(hwnd: windows::Win32::Foundation::HWND, item: &Item, rect: RECT) {
    let space = bars::shadow_space(item.monitor.scale_factor);
    let rect = RECT {
        left: rect.left - space,
        top: rect.top - space,
        right: rect.right + space,
        bottom: rect.bottom + space,
    };
    let _ = appbar::place_window(hwnd, Placement { rect }, true);
}

/// Puts the widget at its place, shown or hidden like its dock.
fn place(app: &AppHandle, label: &str) {
    let Some(item) = item(app, label) else { return };
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else { return };
    match dock_rect(app, &item) {
        Some(dock) if item.visible => {
            let rect = rect_at(&item, dock, home_left(&item, dock));
            // Twice: a move to a monitor with another DPI makes Windows resize the window.
            show_at(hwnd, &item, rect);
            show_at(hwnd, &item, rect);
        }
        _ => appbar::hide_window(hwnd),
    }
}

/// The dock `bar` was shown or hidden: its widgets do the same.
pub fn follow_dock(app: &AppHandle, bar: &str, visible: bool) {
    let labels: Vec<String> = match app.state::<WidgetsState>().items.lock() {
        Ok(mut items) => items
            .iter_mut()
            .filter(|(_, item)| item.bar == bar)
            .map(|(label, item)| {
                item.visible = visible;
                label.clone()
            })
            .collect(),
        Err(_) => return,
    };
    for label in labels {
        place(app, &label);
    }
}

/// Room the widgets of the monitor `monitor_id` take beside its dock (logical pixels, the gap
/// included). The dock leaves it free, or a widget without room would be pushed over it.
pub fn room_beside_dock(app: &AppHandle, config: &Config, monitor_id: &str) -> f64 {
    let widgets = config.monitor(monitor_id).widgets;
    if !widgets.any() || widgets.weather.anchor == WidgetAnchor::Free {
        return 0.0;
    }
    let width = app
        .state::<WidgetsState>()
        .items
        .lock()
        .ok()
        .and_then(|items| {
            items
                .get(&format!("{PREFIX}{monitor_id}"))
                .map(|item| item.width)
        })
        .unwrap_or(INITIAL_WIDTH_LOGICAL);
    DOCK_GAP_LOGICAL + width
}

/// Whether `widgets` of them show only the essential on a monitor `logical_width` wide.
fn is_compact(logical_width: f64, widgets: usize) -> bool {
    logical_width
        < COMPACT_BELOW_LOGICAL + COMPACT_PER_EXTRA_LOGICAL * widgets.saturating_sub(1) as f64
}

/// Creates, updates or removes the widget windows after the bars were placed. Only the main
/// monitor gets widgets for now, and only while it has a dock.
pub fn reconcile(app: &AppHandle, config: &Config, primary: Option<&MonitorInfo>) -> Result<()> {
    let wanted = primary.and_then(|monitor| {
        let settings = config.monitor(&monitor.id);
        let widgets: WidgetsConfig = settings.widgets;
        (settings.enabled && widgets.any()).then(|| (monitor.clone(), widgets))
    });
    let wanted_label = wanted
        .as_ref()
        .map(|(monitor, _)| format!("{PREFIX}{}", monitor.id));

    for (label, window) in app.webview_windows() {
        if is_widget(&label) && Some(&label) != wanted_label.as_ref() {
            let removed = app
                .state::<WidgetsState>()
                .items
                .lock()
                .ok()
                .and_then(|mut items| items.remove(&label));
            window.destroy()?;
            // Its dock takes back the room it left to it.
            if let Some(removed) = removed {
                bars::refresh_place(app, &removed.bar);
            }
        }
    }
    let (Some((monitor, widgets)), Some(label)) = (wanted, wanted_label) else {
        return Ok(());
    };

    let bar = format!("bar-{}", monitor.id);
    let dock = bar.clone();
    let WidgetsConfig {
        weather,
        system,
        batteries,
        timer,
    } = widgets;
    let count = [weather.enabled, system, batteries, timer.enabled]
        .into_iter()
        .filter(|on| *on)
        .count();
    let context = WidgetContext {
        monitor_id: monitor.id.clone(),
        orientation: monitor.orientation,
        weather: weather.enabled,
        system,
        batteries,
        timer: timer.enabled.then_some(timer),
        place: weather.place.clone(),
        auto_hide: config.monitor_for(&monitor.id, &monitor.id).auto_hide,
        compact: is_compact(f64::from(monitor.width) / monitor.scale_factor, count),
    };
    let visible = app
        .get_webview_window(&bar)
        .and_then(|window| window.hwnd().ok())
        .is_some_and(appbar::is_shown);
    if let Ok(mut items) = app.state::<WidgetsState>().items.lock() {
        let width = items
            .get(&label)
            .map_or(INITIAL_WIDTH_LOGICAL, |item| item.width);
        items.insert(
            label.clone(),
            Item {
                monitor,
                bar,
                anchor: weather.anchor,
                x: weather.x,
                width,
                visible,
                context: context.clone(),
            },
        );
    }

    match app.get_webview_window(&label) {
        Some(window) => window.emit_to(label.as_str(), "widget-context", &context)?,
        None => {
            let window = bars::create_window(app, &label)?;
            let hwnd = window.hwnd()?;
            appbar::strip_frame(hwnd);
            appbar::guard_frame(hwnd);
            appbar::make_non_activating(hwnd);
        }
    }
    // The dock was placed before the widget was known: it may have to leave it room.
    bars::refresh_place(app, &dock);
    place(app, &label);
    Ok(())
}

pub fn is_widget(label: &str) -> bool {
    label.starts_with(PREFIX)
}

/// The page asks what it shows (on load; later changes come as `widget-context` events).
#[tauri::command]
pub fn widget_context(app: AppHandle, window: WebviewWindow) -> Option<WidgetContext> {
    item(&app, window.label()).map(|item| item.context)
}

/// The page reports how wide its content is, so the widget hugs it.
#[tauri::command]
pub fn set_widget_width(app: AppHandle, window: WebviewWindow, width: f64) {
    if !width.is_finite() || width <= 0.0 {
        return;
    }
    let changed = app
        .state::<WidgetsState>()
        .items
        .lock()
        .ok()
        .and_then(|mut items| {
            let item = items.get_mut(window.label())?;
            let changed = (item.width - width).abs() >= 0.5;
            item.width = width;
            Some(changed)
        })
        .unwrap_or(false);
    if changed && let Some(item) = item(&app, window.label()) {
        // The dock first makes room (it may move), then the widget takes its place beside it.
        if item.anchor != WidgetAnchor::Free {
            bars::make_room(&app, &item.monitor, DOCK_GAP_LOGICAL + width);
            bars::refresh_place(&app, &item.bar);
        }
        place(&app, window.label());
    }
}

/// Called when the pointer goes down on the widget: it follows the mouse sideways until the
/// button is released, then its place is saved in `config.json`.
#[tauri::command]
pub fn start_widget_drag(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    let label = window.label().to_string();
    let Some(item) = item(&app, &label) else {
        return Ok(());
    };
    let (Some(cursor), Ok(position)) = (bars::cursor_x(), window.outer_position()) else {
        return Ok(());
    };
    // The visible widget starts after the shadow room of its window.
    let start_left = position.x + bars::shadow_space(item.monitor.scale_factor);
    let grab = cursor - start_left;
    std::thread::spawn(move || {
        let magnet = (MAGNET_LOGICAL * item.monitor.scale_factor).round() as i32;
        let mut anchor = item.anchor;
        let mut target = start_left;
        // A spring moves the widget: snappy while it follows the pointer, with a small bounce
        // when it sticks to the dock. `shown` is fractional so the motion converges smoothly.
        let mut shown = f64::from(start_left);
        let mut velocity = 0.0_f64;
        let mut placed = start_left;
        let mut released: Option<Instant> = None;
        let mut last = Instant::now();
        DRAGGING.store(true, Ordering::SeqCst);
        loop {
            std::thread::sleep(Duration::from_millis(DRAG_FRAME_MS));
            let Some(dock) = dock_rect(&app, &item) else {
                break;
            };
            let held = bars::left_button_down();
            if held {
                if let Some(cursor) = bars::cursor_x() {
                    let (right, left) = dock_spots(&item, dock);
                    let (left_min, left_max, _) = limits(&item);
                    (anchor, target) = choose(
                        cursor - grab,
                        right,
                        left,
                        anchor,
                        magnet,
                        (left_min, left_max),
                    );
                    target = rect_at(&item, dock, target).left;
                }
            } else if released.is_none() {
                released = Some(Instant::now());
            }
            let dt = last.elapsed().as_secs_f64().min(0.03);
            last = Instant::now();
            // The bounce is only for the last few pixels of a snap: a long trip (to the other
            // side of the dock) glides without one.
            let far = (f64::from(target) - shown).abs() > f64::from(magnet) * 2.0;
            let (omega, zeta) = if anchor == WidgetAnchor::Free || far {
                (FOLLOW_OMEGA, 1.0)
            } else {
                (STICK_OMEGA, STICK_DAMPING)
            };
            let accel = omega * omega * (f64::from(target) - shown) - 2.0 * zeta * omega * velocity;
            velocity += accel * dt;
            shown += velocity * dt;

            let settled = (f64::from(target) - shown).abs() < 0.5 && velocity.abs() < 30.0;
            let timed_out =
                released.is_some_and(|at| at.elapsed() > Duration::from_millis(SETTLE_MAX_MS));
            if !held && (settled || timed_out) {
                shown = f64::from(target);
            }
            let left = shown.round() as i32;
            if left != placed
                && let Ok(hwnd) = window.hwnd()
            {
                placed = left;
                // Not clamped by `rect_at`: the bounce may briefly pass the stuck place.
                let (.., width) = limits(&item);
                let rect = RECT {
                    left,
                    top: dock.top,
                    right: left + width,
                    bottom: dock.bottom,
                };
                show_at(hwnd, &item, rect);
            }
            if !held && (settled || timed_out) {
                break;
            }
        }
        DRAGGING.store(false, Ordering::SeqCst);
        let placed = target;
        // A plain click: nothing moved, nothing to save.
        if anchor == item.anchor && (anchor != WidgetAnchor::Free || placed == start_left) {
            return;
        }
        let x = (anchor == WidgetAnchor::Free)
            .then(|| (f64::from(placed - item.monitor.x) / item.monitor.scale_factor).round());
        if let Ok(mut items) = app.state::<WidgetsState>().items.lock()
            && let Some(entry) = items.get_mut(&label)
        {
            entry.anchor = anchor;
            entry.x = x;
        }
        let saved = Config::read(&app).and_then(|mut config| {
            let entry = config.monitors.entry(item.monitor.id.clone()).or_default();
            entry.widgets.weather.anchor = anchor;
            entry.widgets.weather.x = x;
            config.write(&app)
        });
        if let Err(err) = saved {
            crate::log_error!("cannot remember the widget position: {err:#}");
        }
    });
    Ok(())
}

/// The widget settings of a monitor, for the settings window.
#[tauri::command]
pub fn get_widgets(app: AppHandle, monitor_id: String) -> Result<WidgetsConfig, String> {
    Config::read(&app)
        .map(|config| config.monitor(&monitor_id).widgets)
        .map_err(|err| format!("{err:#}"))
}

/// Turns the system, battery and focus timer widgets of a monitor on or off.
#[tauri::command]
pub fn save_widgets(
    app: AppHandle,
    monitor_id: String,
    system: bool,
    batteries: bool,
    timer: TimerWidget,
) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app)?;
        let entry = config.monitors.entry(monitor_id).or_default();
        entry.widgets.system = system;
        entry.widgets.batteries = batteries;
        entry.widgets.timer = TimerWidget {
            minutes: timer.minutes.clamp(1, 180),
            ..timer
        };
        config.write(&app)
    };
    save().map_err(|err| format!("{err:#}"))
}

/// Turns the weather widget of a monitor on or off and sets its city (`None` keeps it).
#[tauri::command]
pub fn save_weather_widget(
    app: AppHandle,
    monitor_id: String,
    enabled: bool,
    place: Option<Place>,
) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app)?;
        let entry = config.monitors.entry(monitor_id).or_default();
        entry.widgets.weather.enabled = enabled;
        if place.is_some() {
            entry.widgets.weather.place = place;
        }
        config.write(&app)
    };
    // The config watcher then updates the widget windows.
    save().map_err(|err| format!("{err:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Dock spots: stuck right at 1000, stuck left at 500 (the dock is in between).
    const RIGHT: i32 = 1000;
    const LEFT: i32 = 500;
    // A monitor wide enough for both.
    const ROOMY: (i32, i32) = (0, 2000);

    #[test]
    fn more_widgets_go_compact_sooner() {
        // 1080p at 125%: one widget in full, three of them to the essential.
        assert!(!is_compact(1536.0, 1));
        assert!(is_compact(1536.0, 3));
        assert!(is_compact(1280.0, 1));
        assert!(!is_compact(1920.0, 3));
    }

    #[test]
    fn sticks_within_the_magnet() {
        assert_eq!(
            choose(1030, RIGHT, LEFT, WidgetAnchor::Free, 40, ROOMY),
            (WidgetAnchor::Right, RIGHT)
        );
        assert_eq!(
            choose(470, RIGHT, LEFT, WidgetAnchor::Free, 40, ROOMY),
            (WidgetAnchor::Left, LEFT)
        );
        // Once stuck, it holds up to twice the magnet.
        assert_eq!(
            choose(1070, RIGHT, LEFT, WidgetAnchor::Right, 40, ROOMY),
            (WidgetAnchor::Right, RIGHT)
        );
        assert_eq!(
            choose(1090, RIGHT, LEFT, WidgetAnchor::Right, 40, ROOMY),
            (WidgetAnchor::Free, 1090)
        );
    }

    #[test]
    fn never_overlaps_the_dock() {
        assert_eq!(
            choose(700, RIGHT, LEFT, WidgetAnchor::Free, 40, ROOMY),
            (WidgetAnchor::Left, LEFT)
        );
        assert_eq!(
            choose(800, RIGHT, LEFT, WidgetAnchor::Free, 40, ROOMY),
            (WidgetAnchor::Right, RIGHT)
        );
    }

    #[test]
    fn a_side_without_room_is_not_offered() {
        // The dock is at the left edge: the left place (500) is off the monitor.
        let within = (600, 2000);
        assert_eq!(
            choose(600, RIGHT, LEFT, WidgetAnchor::Left, 40, within),
            (WidgetAnchor::Right, RIGHT)
        );
        // At the right edge, dragged past it: back to the left of the dock.
        let within = (0, 900);
        assert_eq!(
            choose(1500, RIGHT, LEFT, WidgetAnchor::Free, 40, within),
            (WidgetAnchor::Left, LEFT)
        );
    }
}
