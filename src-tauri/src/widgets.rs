//! Widgets: small glass windows apart from the dock but on its line (same height, same
//! bottom), so they stay in the strip the dock reserves and never cover a maximised window.
//! Each one sticks to a side of the dock by default (and follows it), or is dragged sideways
//! to a free place; it snaps back to the dock when dropped near it. Remembered per monitor.
//!
//! One window per widget and monitor, labelled `widget-weather-<monitor_id>`. For now only the
//! main monitor has widgets (it is the landscape one). A widget shows and hides with the dock
//! of its monitor (hidden dock, full-screen window).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::Result;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::RECT;

use crate::appbar;
use crate::bars::{self, Placement};
use crate::config::{Config, Place, WeatherWidget, WidgetAnchor};
use crate::monitors::MonitorInfo;

const PREFIX: &str = "widget-weather-";
/// Free space kept between a widget and the sides of its monitor, in logical pixels.
const SIDE_MARGIN_LOGICAL: f64 = 24.0;
/// Width before the page has measured its content, in logical pixels.
const INITIAL_WIDTH_LOGICAL: f64 = 160.0;
/// Space between the dock and a widget stuck to it, in logical pixels.
const DOCK_GAP_LOGICAL: f64 = 22.0;
/// How close to a side of the dock (logical pixels) a dragged widget sticks to it.
const MAGNET_LOGICAL: f64 = 40.0;
/// Spring of a dragged widget that follows the pointer (angular frequency, 1/s; no bounce).
const FOLLOW_OMEGA: f64 = 42.0;
/// Spring of a widget that sticks to the dock: a little slower, with a small bounce.
const STICK_OMEGA: f64 = 24.0;
const STICK_DAMPING: f64 = 0.5;
/// Upper bound of the end of the motion after the button is released, in milliseconds.
const SETTLE_MAX_MS: u64 = 700;
/// Interval between two frames of a drag, in milliseconds.
const DRAG_FRAME_MS: u64 = 8;

/// What a widget's page needs. Mirrored by `WidgetContext` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct WidgetContext {
    pub kind: &'static str,
    pub monitor_id: String,
    /// The city of the weather widget, `None` until the user picks one.
    pub place: Option<Place>,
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
fn dock_rect(app: &AppHandle, item: &Item) -> Option<RECT> {
    Some(bars::geometry(app, &item.bar)?.rect)
}

/// Physical left edges of the widget stuck just right and just left of the dock.
fn dock_spots(item: &Item, dock: RECT) -> (i32, i32) {
    let gap = (DOCK_GAP_LOGICAL * item.monitor.scale_factor).round() as i32;
    let (.., width) = limits(item);
    (dock.right + gap, dock.left - gap - width)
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
            choose(wanted, right, left, WidgetAnchor::Free, 0).1
        }
        _ => right,
    }
}

/// Where a widget dragged to `wanted` (physical left edge) goes, given the places stuck right
/// and left of the dock: it sticks to a side within `magnet` (twice that once stuck, so it does
/// not flicker), never overlaps the dock (it is pushed to the nearest side), and stays free
/// further away.
fn choose(
    wanted: i32,
    right: i32,
    left: i32,
    anchor: WidgetAnchor,
    magnet: i32,
) -> (WidgetAnchor, i32) {
    let near =
        |spot: i32, stuck: bool| (wanted - spot).abs() <= if stuck { magnet * 2 } else { magnet };
    if near(right, anchor == WidgetAnchor::Right) {
        (WidgetAnchor::Right, right)
    } else if near(left, anchor == WidgetAnchor::Left) {
        (WidgetAnchor::Left, left)
    } else if wanted > left && wanted < right {
        if wanted - left < right - wanted {
            (WidgetAnchor::Left, left)
        } else {
            (WidgetAnchor::Right, right)
        }
    } else {
        (WidgetAnchor::Free, wanted)
    }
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
            let _ = appbar::place_window(hwnd, Placement { rect }, true);
            let _ = appbar::place_window(hwnd, Placement { rect }, true);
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

/// Creates, updates or removes the widget windows after the bars were placed. Only the main
/// monitor gets widgets for now, and only while it has a dock.
pub fn reconcile(app: &AppHandle, config: &Config, primary: Option<&MonitorInfo>) -> Result<()> {
    let wanted = primary.and_then(|monitor| {
        let settings = config.monitor(&monitor.id);
        let weather: WeatherWidget = settings.widgets.weather;
        (settings.enabled && weather.enabled).then(|| (monitor.clone(), weather))
    });
    let wanted_label = wanted
        .as_ref()
        .map(|(monitor, _)| format!("{PREFIX}{}", monitor.id));

    for (label, window) in app.webview_windows() {
        if is_widget(&label) && Some(&label) != wanted_label.as_ref() {
            if let Ok(mut items) = app.state::<WidgetsState>().items.lock() {
                items.remove(&label);
            }
            window.destroy()?;
        }
    }
    let (Some((monitor, weather)), Some(label)) = (wanted, wanted_label) else {
        return Ok(());
    };

    let bar = format!("bar-{}", monitor.id);
    let context = WidgetContext {
        kind: "weather",
        monitor_id: monitor.id.clone(),
        place: weather.place.clone(),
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
    if changed {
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
    let grab = cursor - position.x;
    std::thread::spawn(move || {
        let magnet = (MAGNET_LOGICAL * item.monitor.scale_factor).round() as i32;
        let mut anchor = item.anchor;
        let mut target = position.x;
        // A spring moves the widget: snappy while it follows the pointer, with a small bounce
        // when it sticks to the dock. `shown` is fractional so the motion converges smoothly.
        let mut shown = f64::from(position.x);
        let mut velocity = 0.0_f64;
        let mut placed = position.x;
        let mut released: Option<Instant> = None;
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(DRAG_FRAME_MS));
            let Some(dock) = dock_rect(&app, &item) else {
                break;
            };
            let held = bars::left_button_down();
            if held {
                if let Some(cursor) = bars::cursor_x() {
                    let (right, left) = dock_spots(&item, dock);
                    (anchor, target) = choose(cursor - grab, right, left, anchor, magnet);
                    target = rect_at(&item, dock, target).left;
                }
            } else if released.is_none() {
                released = Some(Instant::now());
            }
            let dt = last.elapsed().as_secs_f64().min(0.03);
            last = Instant::now();
            let (omega, zeta) = if anchor == WidgetAnchor::Free {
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
                let _ = appbar::place_window(hwnd, Placement { rect }, true);
            }
            if !held && (settled || timed_out) {
                break;
            }
        }
        let placed = target;
        // A plain click: nothing moved, nothing to save.
        if anchor == item.anchor && (anchor != WidgetAnchor::Free || placed == position.x) {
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
            eprintln!("cannot remember the widget position: {err:#}");
        }
    });
    Ok(())
}

/// The weather widget settings of a monitor, for the settings window.
#[tauri::command]
pub fn get_weather_widget(app: AppHandle, monitor_id: String) -> Result<WeatherWidget, String> {
    Config::read(&app)
        .map(|config| config.monitor(&monitor_id).widgets.weather)
        .map_err(|err| format!("{err:#}"))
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

    #[test]
    fn sticks_within_the_magnet() {
        assert_eq!(
            choose(1030, RIGHT, LEFT, WidgetAnchor::Free, 40),
            (WidgetAnchor::Right, RIGHT)
        );
        assert_eq!(
            choose(470, RIGHT, LEFT, WidgetAnchor::Free, 40),
            (WidgetAnchor::Left, LEFT)
        );
        // Once stuck, it holds up to twice the magnet.
        assert_eq!(
            choose(1070, RIGHT, LEFT, WidgetAnchor::Right, 40),
            (WidgetAnchor::Right, RIGHT)
        );
        assert_eq!(
            choose(1090, RIGHT, LEFT, WidgetAnchor::Right, 40),
            (WidgetAnchor::Free, 1090)
        );
    }

    #[test]
    fn never_overlaps_the_dock() {
        assert_eq!(
            choose(700, RIGHT, LEFT, WidgetAnchor::Free, 40),
            (WidgetAnchor::Left, LEFT)
        );
        assert_eq!(
            choose(800, RIGHT, LEFT, WidgetAnchor::Free, 40),
            (WidgetAnchor::Right, RIGHT)
        );
    }
}
