//! The sidebar: a thin glass column at the left or right edge of a landscape monitor, holding the
//! widgets of that monitor instead of the dock line. It is the dock turned a quarter: as thick as
//! the dock is high, as tall as its content, centred between the top of the monitor and the
//! dock's strip. It reserves its strip with the AppBar API, so maximised windows stop beside it.
//!
//! One window per monitor, labelled `sidebar-<monitor_id>`. Its page is the widget page, laid out
//! in a column (it gets the same `WidgetContext`, with the edge in `sidebar`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::RECT;

use crate::bars::{self, BarGeometry, Placement};
use crate::config::{Config, SidebarSide};
use crate::monitors::{MonitorInfo, Orientation};
use crate::widgets::{self, WidgetContext};
use crate::{appbar, fullscreen, theme};

const PREFIX: &str = "sidebar-";
/// Free space between the sidebar and the edge of its monitor (logical pixels), as below the dock.
const OUTER_MARGIN_LOGICAL: f64 = 20.0;
/// Free space on its inner side, and above the dock strip (logical pixels), as above the dock.
const INNER_MARGIN_LOGICAL: f64 = 16.0;
/// Height before the page has measured its content, in logical pixels.
const INITIAL_HEIGHT_LOGICAL: f64 = 240.0;

/// The edge of the monitor a sidebar stands along. Mirrored in `src/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Left,
    Right,
}

#[derive(Debug, Clone)]
struct Item {
    monitor: MonitorInfo,
    edge: Edge,
    /// Content height reported by the page, logical pixels.
    height: f64,
    /// Strip last reserved with the shell: asked again only when it changes.
    reserved: Option<RECT>,
    /// Where the window must be (physical pixels, shadow room included).
    target: Option<RECT>,
    context: WidgetContext,
}

#[derive(Default)]
pub struct SidebarState {
    items: Mutex<HashMap<String, Item>>,
}

pub fn is_sidebar(label: &str) -> bool {
    label.starts_with(PREFIX)
}

fn item(app: &AppHandle, label: &str) -> Option<Item> {
    app.state::<SidebarState>()
        .items
        .lock()
        .ok()?
        .get(label)
        .cloned()
}

/// Changes the stored item `label`, if it is still there.
fn update(app: &AppHandle, label: &str, change: impl FnOnce(&mut Item)) {
    if let Ok(mut items) = app.state::<SidebarState>().items.lock()
        && let Some(item) = items.get_mut(label)
    {
        change(item);
    }
}

/// The edge a sidebar takes on `monitor`: the one asked for, or the outer one (right, unless
/// another monitor touches it there and none on the left: a sidebar between two monitors would
/// be in the way of the mouse going from one to the other).
fn edge_of(side: SidebarSide, monitor: &MonitorInfo, monitors: &[MonitorInfo]) -> Edge {
    let overlaps = |other: &MonitorInfo| {
        other.y < monitor.y + monitor.height as i32 && monitor.y < other.y + other.height as i32
    };
    let beside = |near: &dyn Fn(&MonitorInfo) -> bool| {
        monitors
            .iter()
            .any(|other| other.id != monitor.id && overlaps(other) && near(other))
    };
    let (left_edge, right_edge) = (monitor.x, monitor.x + monitor.width as i32);
    match side {
        SidebarSide::Left => Edge::Left,
        SidebarSide::Right => Edge::Right,
        SidebarSide::Auto => {
            let right = beside(&|other| (other.x - right_edge).abs() <= 2);
            let left = beside(&|other| (other.x + other.width as i32 - left_edge).abs() <= 2);
            if right && !left {
                Edge::Left
            } else {
                Edge::Right
            }
        }
    }
}

/// Where a sidebar goes (physical pixels): the strip it reserves along its edge (the whole height
/// of the monitor), and the visible column, `thickness` wide and `height` tall (logical), centred
/// between the top of the monitor and `bottom` (the dock's strip, or the native taskbar).
fn layout(
    monitor: RECT,
    edge: Edge,
    scale: f64,
    thickness: f64,
    height: f64,
    bottom: i32,
) -> (RECT, RECT) {
    let px = |logical: f64| (logical * scale).round() as i32;
    let (outer, inner, thick) = (
        px(OUTER_MARGIN_LOGICAL),
        px(INNER_MARGIN_LOGICAL),
        px(thickness),
    );
    let strip_width = outer + thick + inner;
    let (strip_left, left) = match edge {
        Edge::Left => (monitor.left, monitor.left + outer),
        Edge::Right => (monitor.right - strip_width, monitor.right - outer - thick),
    };
    let strip = RECT {
        left: strip_left,
        top: monitor.top,
        right: strip_left + strip_width,
        bottom: monitor.bottom,
    };
    let (span_top, span_bottom) = (monitor.top + outer, bottom.min(monitor.bottom) - inner);
    let room = (span_bottom - span_top).max(1);
    let tall = px(height).clamp(1, room);
    let top = span_top + (room - tall) / 2;
    let column = RECT {
        left,
        top,
        right: left + thick,
        bottom: top + tall,
    };
    (strip, column)
}

/// The window around a visible rectangle: larger by the shadow room on every side.
fn outset(rect: RECT, space: i32) -> RECT {
    RECT {
        left: rect.left - space,
        top: rect.top - space,
        right: rect.right + space,
        bottom: rect.bottom + space,
    }
}

/// Reserves the sidebar's strip and puts its window in place, or hides it under a full-screen
/// window.
pub fn place(app: &AppHandle, label: &str) {
    let Some(item) = item(app, label) else { return };
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else { return };
    let scale = item.monitor.scale_factor;
    let monitor = bars::monitor_rect(&item.monitor);
    let bottom = bars::strip_top(app, &item.monitor.id)
        .unwrap_or_else(|| appbar::bottom_strip(monitor, 0).top);
    let (strip, column) = layout(
        monitor,
        item.edge,
        scale,
        theme::look().height_landscape,
        item.height,
        bottom,
    );
    if item.reserved != Some(strip) {
        appbar::reserve_side(hwnd, strip, item.edge == Edge::Left);
    }
    let target = outset(column, bars::shadow_space(scale));
    update(app, label, |item| {
        item.reserved = Some(strip);
        item.target = Some(target);
    });
    if fullscreen::is_covered(label) {
        appbar::hide_window(hwnd);
        return;
    }
    // Twice: a move to a monitor with another DPI makes Windows resize the window.
    let placement = Placement { rect: target };
    let _ = appbar::place_window(hwnd, placement, true);
    let _ = appbar::place_window(hwnd, placement, true);
}

/// Creates, updates or removes the sidebars after the docks were placed (they stop above them).
pub fn reconcile(
    app: &AppHandle,
    config: &Config,
    monitors: &[MonitorInfo],
    primary_id: &str,
) -> Result<()> {
    let wanted: Vec<(String, MonitorInfo, Edge, WidgetContext)> = monitors
        .iter()
        .filter(|monitor| monitor.orientation == Orientation::Landscape)
        .filter_map(|monitor| {
            let side = config.monitor(&monitor.id).widgets.sidebar.side;
            let edge = edge_of(side, monitor, monitors);
            let context = widgets::sidebar_context(config, monitor, primary_id, edge)?;
            Some((
                format!("{PREFIX}{}", monitor.id),
                monitor.clone(),
                edge,
                context,
            ))
        })
        .collect();

    {
        let state = app.state::<SidebarState>();
        let mut items = state
            .items
            .lock()
            .map_err(|_| anyhow!("sidebar state poisoned"))?;
        items.retain(|label, _| wanted.iter().any(|(other, ..)| other == label));
        for (label, monitor, edge, context) in &wanted {
            let before = items.get(label);
            let height = before.map_or(INITIAL_HEIGHT_LOGICAL, |item| item.height);
            // Another edge or monitor: the strip is asked for again.
            let same = |item: &&Item| {
                let (a, b) = (&item.monitor, monitor);
                item.edge == *edge
                    && (a.x, a.y, a.width, a.height) == (b.x, b.y, b.width, b.height)
                    && a.scale_factor == b.scale_factor
            };
            let reserved = before.filter(same).and_then(|item| item.reserved);
            items.insert(
                label.clone(),
                Item {
                    monitor: monitor.clone(),
                    edge: *edge,
                    height,
                    reserved,
                    target: None,
                    context: context.clone(),
                },
            );
        }
    }
    // Windows left over from a monitor unplugged or turned, or a sidebar turned off.
    for (label, window) in app.webview_windows() {
        if is_sidebar(&label) && !wanted.iter().any(|(other, ..)| *other == label) {
            if let Ok(hwnd) = window.hwnd() {
                appbar::unregister(hwnd);
            }
            window.destroy()?;
        }
    }
    for (label, _, _, context) in &wanted {
        match app.get_webview_window(label) {
            Some(window) => window.emit_to(label.as_str(), "widget-context", context)?,
            None => {
                let window = bars::create_window(app, label)?;
                let hwnd = window.hwnd()?;
                appbar::strip_frame(hwnd);
                appbar::guard_frame(hwnd);
                appbar::make_non_activating(hwnd);
                appbar::register(hwnd)?;
            }
        }
        place(app, label);
    }
    Ok(())
}

/// The page asks what it shows (on load; later changes come as `widget-context` events).
#[tauri::command]
pub fn sidebar_context(app: AppHandle, window: WebviewWindow) -> Option<WidgetContext> {
    item(&app, window.label()).map(|item| item.context)
}

/// The page reports how tall its content is, so the column hugs it.
#[tauri::command]
pub fn set_sidebar_height(app: AppHandle, window: WebviewWindow, height: f64) {
    let label = window.label().to_string();
    let Some(before) = item(&app, &label) else {
        return;
    };
    if !height.is_finite() || height <= 0.0 || (before.height - height).abs() < 0.5 {
        return;
    }
    update(&app, &label, |item| item.height = height);
    place(&app, &label);
}

/// Where a popup opened from the sidebar `label` goes: beside it, on the inner side.
pub fn geometry(app: &AppHandle, label: &str) -> Option<(BarGeometry, Edge)> {
    let item = item(app, label)?;
    let scale = item.monitor.scale_factor;
    let space = bars::shadow_space(scale);
    let target = item.target?;
    let geometry = BarGeometry {
        rect: RECT {
            left: target.left + space,
            top: target.top + space,
            right: target.right - space,
            bottom: target.bottom - space,
        },
        scale,
        monitor: bars::monitor_rect(&item.monitor),
        monitor_id: item.monitor.id,
    };
    Some((geometry, item.edge))
}

/// The monitor rectangle of the sidebar `label` (physical pixels), for the full-screen watch.
pub fn monitor_of(app: &AppHandle, label: &str) -> Option<RECT> {
    item(app, label).map(|item| bars::monitor_rect(&item.monitor))
}

/// Puts a sidebar back on its place if something else (the shell, a display change) moved or
/// resized it. Bounded, so a fight with the shell cannot spin.
pub fn keep_in_place(window: &tauri::Window) {
    static BURST: Mutex<Option<(Instant, u32)>> = Mutex::new(None);

    let app = window.app_handle();
    let Some(target) = item(app, window.label()).and_then(|item| item.target) else {
        return;
    };
    if fullscreen::is_covered(window.label()) {
        return;
    }
    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let in_place = position.x == target.left
        && position.y == target.top
        && size.width as i32 == target.right - target.left
        && size.height as i32 == target.bottom - target.top;
    if in_place {
        return;
    }
    if let Ok(mut burst) = BURST.lock() {
        let now = Instant::now();
        let (since, count) = burst.get_or_insert((now, 0));
        if now.duration_since(*since) > Duration::from_secs(2) {
            *since = now;
            *count = 0;
        }
        *count += 1;
        if *count > 20 {
            return;
        }
    }
    if let Ok(hwnd) = window.hwnd() {
        let _ = appbar::place_window(hwnd, Placement { rect: target }, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(id: &str, x: i32, width: u32, height: u32) -> MonitorInfo {
        MonitorInfo {
            id: id.into(),
            x,
            y: 0,
            width,
            height,
            scale_factor: 1.0,
            orientation: if height > width {
                Orientation::Portrait
            } else {
                Orientation::Landscape
            },
        }
    }

    const SCREEN: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn a_right_sidebar_reserves_its_edge_and_centres_above_the_dock() {
        // Dock strip from 972 (72 + 16 + 20 = 108 px).
        let (strip, column) = layout(SCREEN, Edge::Right, 1.0, 72.0, 300.0, 972);
        assert_eq!((strip.left, strip.right), (1920 - 108, 1920));
        assert_eq!((strip.top, strip.bottom), (0, 1080));
        assert_eq!((column.left, column.right), (1920 - 20 - 72, 1920 - 20));
        // Between 20 and 972 - 16 = 956: 936 px of room, 300 used.
        assert_eq!((column.top, column.bottom), (20 + 318, 20 + 318 + 300));
    }

    #[test]
    fn a_left_sidebar_at_150_percent() {
        let (strip, column) = layout(SCREEN, Edge::Left, 1.5, 72.0, 200.0, 1080);
        assert_eq!((strip.left, strip.right), (0, 30 + 108 + 24));
        assert_eq!((column.left, column.right), (30, 138));
        assert_eq!(column.bottom - column.top, 300);
    }

    #[test]
    fn a_column_taller_than_the_room_is_cut_to_it() {
        let (_, column) = layout(SCREEN, Edge::Right, 1.0, 72.0, 5000.0, 972);
        assert_eq!((column.top, column.bottom), (20, 956));
    }

    #[test]
    fn auto_takes_the_outer_edge() {
        let main = monitor("display1", 0, 1920, 1080);
        let portrait = monitor("display2", 1920, 1080, 1920);
        let alone = [main.clone()];
        assert_eq!(edge_of(SidebarSide::Auto, &main, &alone), Edge::Right);
        // A monitor on the right: the sidebar goes left, out of the mouse's way.
        let pair = [main.clone(), portrait.clone()];
        assert_eq!(edge_of(SidebarSide::Auto, &main, &pair), Edge::Left);
        // The monitor on the right has the other one on its left: it keeps the right edge.
        assert_eq!(edge_of(SidebarSide::Auto, &portrait, &pair), Edge::Right);
        // Asked for: kept, even between two monitors.
        assert_eq!(edge_of(SidebarSide::Right, &main, &pair), Edge::Right);
    }

    #[test]
    fn a_config_without_sidebar_keeps_the_widgets_on_the_dock_line() {
        let config: Config = serde_json::from_str(r#"{"monitors":{"display1":{}}}"#)
            .expect("a config with an empty monitor");
        let widgets = config.monitor("display1").widgets;
        assert!(!widgets.sidebar.enabled);
        assert_eq!(widgets.sidebar.side, SidebarSide::Auto);
        assert!(!widgets.in_sidebar(Orientation::Landscape));
    }
}
