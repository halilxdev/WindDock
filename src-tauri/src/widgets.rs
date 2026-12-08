//! Widgets: small glass docks apart from the dock but on its line (same height, same bottom), so
//! they stay in the strip the dock reserves and never cover a maximised window.
//!
//! A monitor shows its widgets all in one dock (the default) or each in its own. A widget dock
//! sticks to a side of the dock, after the ones already there, and follows the dock; or it is
//! dragged to a free place on the line. Dragged over another monitor that has a dock, it moves
//! there. Places are remembered in `config.json`. The windows show and hide with the dock of
//! their monitor (hidden dock, full-screen window).
//!
//! On a landscape monitor, the widgets may instead stand in a column at its side (`sidebar.rs`):
//! that monitor then has no widget dock.
//!
//! A window label never changes, while a dock may change monitor: the windows are numbered
//! (`widget-1`, `widget-2`...) and matched to what the config wants by monitor and contents.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::{POINT, RECT};

use crate::appbar;
use crate::bars::{self, BarGeometry, Placement};
use crate::config::{
    Config, Place, SidebarConfig, SystemMeter, TimerWidget, WidgetAnchor, WidgetKind, WidgetPlace,
};
use crate::monitors::{self, MonitorInfo, Orientation};
use crate::sidebar::Edge;

const PREFIX: &str = "widget-";
/// Free space kept between a widget and the sides of its monitor, in logical pixels.
const SIDE_MARGIN_LOGICAL: f64 = 24.0;
/// Width before the page has measured its content, in logical pixels.
const INITIAL_WIDTH_LOGICAL: f64 = 160.0;
/// On a monitor narrower than this (logical pixels, e.g. 1080p at 150%), a widget shows only the
/// essential, so that it fits beside the dock; each further widget raises the bar by the second.
const COMPACT_BELOW_LOGICAL: f64 = 1440.0;
const COMPACT_PER_EXTRA_LOGICAL: f64 = 200.0;
/// Space between the dock and a widget stuck to it, and between two widgets, logical pixels.
const DOCK_GAP_LOGICAL: f64 = 22.0;
/// How close to its place beside the dock (logical pixels) a dragged widget sticks there.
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

/// Numbers the widget windows.
static NEXT_WINDOW: AtomicU32 = AtomicU32::new(1);

/// What a widget dock's page needs. Mirrored by `WidgetContext` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct WidgetContext {
    pub monitor_id: String,
    /// The way the monitor stands: the widget takes the sizes of the dock there.
    pub orientation: Orientation,
    /// The widgets this dock holds, in order.
    pub widgets: Vec<WidgetKind>,
    /// Settings of the focus timer.
    pub timer: TimerWidget,
    /// What the widget System shows, in order, and its drive (`None`: that of Windows).
    pub system_meters: Vec<SystemMeter>,
    pub system_disk: Option<String>,
    /// The city of the weather widget, `None` until the user picks one.
    pub place: Option<Place>,
    /// The dock of the monitor is a hidden dock: the widget appears and leaves with it, with
    /// the same animation (`dock-visible` events).
    pub auto_hide: bool,
    /// Narrow monitor: show only the essential.
    pub compact: bool,
    /// The widgets stand in the sidebar of the monitor, along this edge (`None`: a widget dock).
    pub sidebar: Option<Edge>,
}

/// Which widgets a dock holds: all those of its monitor, or one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DockKey {
    Group,
    Single(WidgetKind),
}

#[derive(Debug, Clone)]
struct Item {
    monitor: MonitorInfo,
    /// Label of the dock this widget sits next to.
    bar: String,
    key: DockKey,
    /// Stuck to a side of the dock (and where in the stack), or free.
    place: WidgetPlace,
    /// Content width reported by the page, logical pixels.
    width: f64,
    /// Whether the dock of the monitor is on screen (the widget follows it).
    visible: bool,
    /// The mouse is moving it: placements leave it to the drag.
    dragging: bool,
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

/// Changes the stored item `label`, if it is still there.
fn update(app: &AppHandle, label: &str, change: impl FnOnce(&mut Item)) {
    if let Ok(mut items) = app.state::<WidgetsState>().items.lock()
        && let Some(item) = items.get_mut(label)
    {
        change(item);
    }
}

fn scaled(logical: f64, monitor: &MonitorInfo) -> i32 {
    (logical * monitor.scale_factor).round() as i32
}

fn bar_of(monitor: &MonitorInfo) -> String {
    format!("{}{}", bars::LABEL_PREFIX, monitor.id)
}

// ---------------------------------------------------------------------------------------------
// The arrangement of the widget docks on a dock line: pure, in physical pixels.

/// The stretch of the dock line the widgets may use, and the gap kept around each.
#[derive(Debug, Clone, Copy)]
struct Line {
    min: i32,
    max: i32,
    gap: i32,
}

fn line_of(monitor: &MonitorInfo) -> Line {
    let margin = scaled(SIDE_MARGIN_LOGICAL, monitor);
    Line {
        min: monitor.x + margin,
        max: monitor.x + monitor.width as i32 - margin,
        gap: scaled(DOCK_GAP_LOGICAL, monitor),
    }
}

/// One widget dock on the line.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    width: i32,
    anchor: WidgetAnchor,
    rank: u32,
    /// Wanted left edge of a free piece.
    x: Option<i32>,
}

/// Room the pieces stuck to the dock need on its left and on its right, the gaps included.
fn room_of(line: &Line, pieces: &[Piece]) -> (i32, i32) {
    pieces
        .iter()
        .fold((0, 0), |(left, right), piece| match piece.anchor {
            WidgetAnchor::Left => (left + line.gap + piece.width, right),
            WidgetAnchor::Right => (left, right + line.gap + piece.width),
            WidgetAnchor::Free => (left, right),
        })
}

/// Indexes of the pieces stuck to `side`, from the dock outwards.
fn stack(pieces: &[Piece], side: WidgetAnchor) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..pieces.len())
        .filter(|index| pieces[*index].anchor == side)
        .collect();
    indexes.sort_by_key(|index| (pieces[*index].rank, *index));
    indexes
}

/// The left edge nearest to `wanted` where a piece `width` wide fits on the line without coming
/// closer than the gap to what is `taken`; clamped to the line when there is no such place.
fn nearest_room(line: &Line, taken: &[(i32, i32)], width: i32, wanted: i32) -> i32 {
    let (lowest, highest) = (line.min, (line.max - width).max(line.min));
    let blocked: Vec<(i32, i32)> = taken
        .iter()
        .map(|(left, right)| (left - line.gap - width, right + line.gap))
        .collect();
    let fits = |x: i32| {
        x >= lowest && x <= highest && blocked.iter().all(|(start, end)| x <= *start || x >= *end)
    };
    std::iter::once(wanted.clamp(lowest, highest))
        .chain([lowest, highest])
        .chain(blocked.iter().flat_map(|(start, end)| [*start, *end]))
        .filter(|x| fits(*x))
        .min_by_key(|x| (x - wanted).abs())
        .unwrap_or_else(|| wanted.clamp(lowest, highest))
}

/// Left edges of `pieces` with the dock at `dock`: stacked outwards from each side of the dock,
/// then the free ones at their place or, if something is there, at the nearest room.
fn arrange(line: &Line, dock: RECT, pieces: &[Piece]) -> Vec<i32> {
    let mut lefts = vec![0; pieces.len()];
    let mut taken = vec![(dock.left, dock.right)];
    let on_line = |left: i32, width: i32| left.clamp(line.min, (line.max - width).max(line.min));
    let mut edge = dock.right + line.gap;
    for index in stack(pieces, WidgetAnchor::Right) {
        let width = pieces[index].width;
        lefts[index] = on_line(edge, width);
        edge = lefts[index] + width + line.gap;
        taken.push((lefts[index], lefts[index] + width));
    }
    let mut edge = dock.left - line.gap;
    for index in stack(pieces, WidgetAnchor::Left) {
        let width = pieces[index].width;
        lefts[index] = on_line(edge - width, width);
        edge = lefts[index] - line.gap;
        taken.push((lefts[index], lefts[index] + width));
    }
    for index in (0..pieces.len()).filter(|index| pieces[*index].anchor == WidgetAnchor::Free) {
        let width = pieces[index].width;
        let wanted = pieces[index].x.unwrap_or(dock.right + line.gap);
        lefts[index] = nearest_room(line, &taken, width, wanted);
        taken.push((lefts[index], lefts[index] + width));
    }
    lefts
}

/// Where a dragged dock is: stuck to a side, `rank` docks away from the dock, or free at `x`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    anchor: WidgetAnchor,
    rank: u32,
    x: Option<i32>,
}

/// The pieces with the dragged one (`width` wide) at `spot`, last: the stack it joins makes
/// room for it, and both stacks are numbered again from the dock outwards.
fn with_spot(others: &[Piece], width: i32, spot: Spot) -> Vec<Piece> {
    let mut pieces = others.to_vec();
    for side in [WidgetAnchor::Left, WidgetAnchor::Right] {
        for (number, index) in stack(others, side).into_iter().enumerate() {
            let number = number as u32;
            let after = spot.anchor == side && number >= spot.rank;
            pieces[index].rank = if after { number + 1 } else { number };
        }
    }
    pieces.push(Piece {
        width,
        anchor: spot.anchor,
        rank: spot.rank,
        x: spot.x,
    });
    pieces
}

/// Where a dragged dock goes when the pointer wants its left edge at `wanted`, and that left
/// edge. `dock_for` gives the dock for the room its stuck widgets need: it moves over to leave
/// it. A place beside the dock (in front of a stack, between two docks, at its end) catches the
/// dragged dock within `magnet` (twice that where it already is, so it does not flicker); further
/// away it is free, never over the dock nor over another widget (it is pushed to the nearest
/// room, or caught by the nearest place beside the dock when that is closer).
fn choose(
    line: &Line,
    dock_for: &dyn Fn((i32, i32)) -> RECT,
    others: &[Piece],
    width: i32,
    wanted: i32,
    current: Spot,
    magnet: i32,
) -> (Spot, i32) {
    let left_of = |spot: Spot| {
        let pieces = with_spot(others, width, spot);
        let dock = dock_for(room_of(line, &pieces));
        let left = arrange(line, dock, &pieces)[others.len()];
        // On a monitor too narrow for the dock and this stack, the place would be on the dock,
        // or the dock pushed off the monitor.
        let beside = left + width + line.gap <= dock.left || left >= dock.right + line.gap;
        let clear = beside && dock.left >= line.min && dock.right <= line.max;
        (left, clear)
    };
    let free = Spot {
        anchor: WidgetAnchor::Free,
        rank: 0,
        x: Some(wanted),
    };
    let (free_left, _) = left_of(free);
    let free_cost = (free_left - wanted).abs();
    let mut best: Option<(i32, Spot, i32)> = None;
    for side in [WidgetAnchor::Right, WidgetAnchor::Left] {
        for rank in 0..=stack(others, side).len() as u32 {
            let spot = Spot {
                anchor: side,
                rank,
                x: None,
            };
            let (left, clear) = left_of(spot);
            if !clear {
                continue;
            }
            let here = current.anchor == side && current.rank == rank;
            let cost = (left - wanted).abs() - if here { magnet * 2 } else { magnet };
            if best.is_none_or(|(lowest, ..)| cost < lowest) {
                best = Some((cost, spot, left));
            }
        }
    }
    match best {
        Some((cost, spot, left)) if cost <= free_cost => (spot, left),
        _ => (
            Spot {
                x: Some(free_left),
                ..free
            },
            free_left,
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// The windows.

fn width_of(item: &Item) -> i32 {
    scaled(item.width, &item.monitor).max(1)
}

fn piece_of(item: &Item) -> Piece {
    Piece {
        width: width_of(item),
        anchor: item.place.anchor,
        rank: item.place.rank,
        x: item
            .place
            .x
            .map(|x| item.monitor.x + scaled(x, &item.monitor)),
    }
}

/// The widget docks of the dock `bar`, in a stable order, without `except`.
fn pieces_of(app: &AppHandle, bar: &str, except: Option<&str>) -> Vec<(String, Piece)> {
    let state = app.state::<WidgetsState>();
    let Ok(items) = state.items.lock() else {
        return Vec::new();
    };
    let mut pieces: Vec<(String, Piece)> = items
        .iter()
        .filter(|(label, item)| item.bar == bar && Some(label.as_str()) != except)
        .map(|(label, item)| (label.clone(), piece_of(item)))
        .collect();
    pieces.sort_by(|a, b| a.0.cmp(&b.0));
    pieces
}

/// The dock of the widget's monitor (physical pixels), `None` while it has none.
/// Read from the dock window itself, not from where it was asked to go: whatever moved it last
/// (a theme change, the shell, a drag), the widgets line up with the dock as it really is.
fn dock_rect(app: &AppHandle, bar: &str, scale: f64) -> Option<RECT> {
    visible_rect(&app.get_webview_window(bar)?, scale)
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
    let dragged = app
        .state::<WidgetsState>()
        .items
        .lock()
        .map(|items| items.values().any(|item| item.bar == bar && item.dragging))
        .unwrap_or(false);
    dragged
        || labels_of(app, bar, true)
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
    for label in labels_of(app, bar, false) {
        let _ = app.emit_to(label.as_str(), "dock-visible", visible);
    }
}

/// The dock `bar` moved or changed size: its widgets go with it (shown or hidden as they were).
pub fn dock_moved(app: &AppHandle, bar: &str) {
    for label in labels_of(app, bar, false) {
        place(app, &label);
    }
}

/// Room the widget docks stuck to the dock `bar` need on its left and on its right (physical
/// pixels, the gaps included). The dock stops there: further, a widget would hit the side of the
/// monitor and the dock would slide over it.
pub fn stuck_room(app: &AppHandle, bar: &str) -> (i32, i32) {
    let state = app.state::<WidgetsState>();
    let Ok(items) = state.items.lock() else {
        return (0, 0);
    };
    let (mut pieces, mut line) = (Vec::new(), None);
    for item in items.values().filter(|item| item.bar == bar) {
        line.get_or_insert_with(|| line_of(&item.monitor));
        pieces.push(piece_of(item));
    }
    line.map_or((0, 0), |line| room_of(&line, &pieces))
}

/// Shows the window of a widget whose visible rectangle is `rect`: the window is larger by the
/// shadow room on every side, like the dock's.
fn show_at(hwnd: windows::Win32::Foundation::HWND, scale: f64, rect: RECT) {
    let space = bars::shadow_space(scale);
    let rect = RECT {
        left: rect.left - space,
        top: rect.top - space,
        right: rect.right + space,
        bottom: rect.bottom + space,
    };
    let _ = appbar::place_window(hwnd, Placement { rect }, true);
}

/// Puts the widget at its place beside the others, shown or hidden like its dock. A dragged
/// widget is left to the drag.
fn place(app: &AppHandle, label: &str) {
    let Some(item) = item(app, label) else { return };
    if item.dragging {
        return;
    }
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else { return };
    let scale = item.monitor.scale_factor;
    match dock_rect(app, &item.bar, scale) {
        Some(dock) if item.visible => {
            let pieces = pieces_of(app, &item.bar, None);
            let Some(index) = pieces.iter().position(|(other, _)| other == label) else {
                return;
            };
            let shapes: Vec<Piece> = pieces.iter().map(|(_, piece)| *piece).collect();
            let left = arrange(&line_of(&item.monitor), dock, &shapes)[index];
            let rect = RECT {
                left,
                top: dock.top,
                right: left + shapes[index].width,
                bottom: dock.bottom,
            };
            // Twice: a move to a monitor with another DPI makes Windows resize the window.
            show_at(hwnd, scale, rect);
            show_at(hwnd, scale, rect);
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

/// Room the widget docks stuck to the dock of `monitor` take (logical pixels, gaps included, both
/// sides together): the dock leaves it free, or a widget without room would be pushed over it.
/// Before the widget windows exist, worked out from the config with their first width.
pub fn room_beside_dock(
    app: &AppHandle,
    config: &Config,
    monitor: &MonitorInfo,
    primary: bool,
) -> f64 {
    let widgets = config.monitor(&monitor.id).widgets;
    // In a sidebar, the widgets leave the dock line alone.
    if widgets.in_sidebar(monitor.orientation) {
        return 0.0;
    }
    measured_room(app, &bar_of(monitor)).unwrap_or_else(|| {
        let kinds = widgets.kinds(primary);
        let stuck = if kinds.is_empty() {
            0
        } else if widgets.grouped {
            usize::from(widgets.group_place().anchor != WidgetAnchor::Free)
        } else {
            kinds
                .iter()
                .filter(|kind| widgets.place_of(**kind, primary).anchor != WidgetAnchor::Free)
                .count()
        };
        stuck as f64 * (DOCK_GAP_LOGICAL + INITIAL_WIDTH_LOGICAL)
    })
}

/// Room the widget docks of the dock `bar` take beside it, as measured by their pages (logical
/// pixels), `None` while the dock has none.
fn measured_room(app: &AppHandle, bar: &str) -> Option<f64> {
    let state = app.state::<WidgetsState>();
    let items = state.items.lock().ok()?;
    let mine: Vec<&Item> = items.values().filter(|item| item.bar == bar).collect();
    (!mine.is_empty()).then(|| {
        mine.iter()
            .filter(|item| item.place.anchor != WidgetAnchor::Free)
            .map(|item| DOCK_GAP_LOGICAL + item.width)
            .sum()
    })
}

/// Whether `widgets` of them show only the essential on a monitor `logical_width` wide.
fn is_compact(logical_width: f64, widgets: usize) -> bool {
    logical_width
        < COMPACT_BELOW_LOGICAL + COMPACT_PER_EXTRA_LOGICAL * widgets.saturating_sub(1) as f64
}

/// The city chosen for the weather on some monitor: a monitor the weather was just added to
/// takes it instead of asking again.
fn any_place(config: &Config) -> Option<Place> {
    let mut ids: Vec<&String> = config.monitors.keys().collect();
    ids.sort();
    ids.into_iter()
        .find_map(|id| config.monitors[id].widgets.weather.place.clone())
}

/// A widget dock the config asks for.
struct Wanted {
    monitor: MonitorInfo,
    key: DockKey,
    place: WidgetPlace,
    context: WidgetContext,
}

/// The widget docks the config asks for, monitor by monitor: only where there is a dock.
fn wanted_docks(config: &Config, monitors: &[MonitorInfo], primary_id: &str) -> Vec<Wanted> {
    let mut wanted = Vec::new();
    for monitor in monitors {
        let settings = config.monitor_for(&monitor.id, primary_id);
        let primary = monitor.id == primary_id;
        let widgets = config.monitor(&monitor.id).widgets;
        let kinds = widgets.kinds(primary);
        if !settings.enabled || kinds.is_empty() || widgets.in_sidebar(monitor.orientation) {
            continue;
        }
        let place = widgets.weather.place.clone().or_else(|| any_place(config));
        let meters = widgets.meters();
        // A System widget with more than two figures is about as wide as one more widget.
        let extra = usize::from(kinds.contains(&WidgetKind::System) && meters.len() > 2);
        let compact = is_compact(
            f64::from(monitor.width) / monitor.scale_factor,
            kinds.len() + extra,
        );
        let context = |list: Vec<WidgetKind>| WidgetContext {
            monitor_id: monitor.id.clone(),
            orientation: monitor.orientation,
            widgets: list,
            timer: widgets.timer.clone(),
            system_meters: meters.clone(),
            system_disk: widgets.disk(),
            place: place.clone(),
            auto_hide: settings.auto_hide,
            compact,
            sidebar: None,
        };
        if widgets.grouped {
            wanted.push(Wanted {
                monitor: monitor.clone(),
                key: DockKey::Group,
                place: widgets.group_place(),
                context: context(kinds.clone()),
            });
        } else {
            for kind in &kinds {
                wanted.push(Wanted {
                    monitor: monitor.clone(),
                    key: DockKey::Single(*kind),
                    place: widgets.place_of(*kind, primary),
                    context: context(vec![*kind]),
                });
            }
        }
    }
    wanted
}

/// What the sidebar of `monitor` shows, along `edge`: all the widgets of the monitor, in order.
/// `None` when they are not in a sidebar, or there are none. Not compact: the column shows each
/// figure under its picture (only the names and second lines go, for want of width).
pub fn sidebar_context(
    config: &Config,
    monitor: &MonitorInfo,
    primary_id: &str,
    edge: Edge,
) -> Option<WidgetContext> {
    let widgets = config.monitor(&monitor.id).widgets;
    let kinds = widgets.kinds(monitor.id == primary_id);
    if !widgets.in_sidebar(monitor.orientation) || kinds.is_empty() {
        return None;
    }
    Some(WidgetContext {
        monitor_id: monitor.id.clone(),
        orientation: monitor.orientation,
        widgets: kinds,
        timer: widgets.timer.clone(),
        system_meters: widgets.meters(),
        system_disk: widgets.disk(),
        place: widgets.weather.place.clone().or_else(|| any_place(config)),
        auto_hide: false,
        compact: false,
        sidebar: Some(edge),
    })
}

/// Creates, updates or removes the widget windows after the bars were placed.
pub fn reconcile(
    app: &AppHandle,
    config: &Config,
    monitors: &[MonitorInfo],
    primary_id: &str,
) -> Result<()> {
    let wanted = wanted_docks(config, monitors, primary_id);
    // Read before taking the lock: asking a window must never happen under it.
    let shown: HashMap<String, bool> = monitors
        .iter()
        .map(|monitor| {
            let bar = bar_of(monitor);
            let visible = app
                .get_webview_window(&bar)
                .and_then(|window| window.hwnd().ok())
                .is_some_and(appbar::is_shown);
            (bar, visible)
        })
        .collect();

    let mut kept: Vec<(String, WidgetContext)> = Vec::new();
    let mut gone: Vec<String> = Vec::new();
    {
        let state = app.state::<WidgetsState>();
        let mut items = state
            .items
            .lock()
            .map_err(|_| anyhow!("widgets state poisoned"))?;
        let mut spare: Vec<String> = items.keys().cloned().collect();
        spare.sort();
        for dock in wanted {
            // The window that already shows these widgets on this monitor, if any.
            let found = spare.iter().position(|label| {
                let item = &items[label];
                item.monitor.id == dock.monitor.id && item.key == dock.key
            });
            let label = match found {
                Some(index) => spare.remove(index),
                None => format!("{PREFIX}{}", NEXT_WINDOW.fetch_add(1, Ordering::SeqCst)),
            };
            let bar = bar_of(&dock.monitor);
            let before = items.get(&label);
            let width = before.map_or(INITIAL_WIDTH_LOGICAL, |item| item.width);
            let dragging = before.is_some_and(|item| item.dragging);
            // The drag decides where a dragged dock is.
            let place = match before {
                Some(item) if dragging => item.place,
                _ => dock.place,
            };
            let visible = shown.get(&bar).copied().unwrap_or(false);
            kept.push((label.clone(), dock.context.clone()));
            items.insert(
                label,
                Item {
                    monitor: dock.monitor,
                    bar,
                    key: dock.key,
                    place,
                    width,
                    visible,
                    dragging,
                    context: dock.context,
                },
            );
        }
        for label in spare {
            items.remove(&label);
            gone.push(label);
        }
    }

    for label in gone {
        if let Some(window) = app.get_webview_window(&label) {
            window.destroy()?;
        }
    }
    for (label, context) in &kept {
        match app.get_webview_window(label) {
            Some(window) => window.emit_to(label.as_str(), "widget-context", context)?,
            None => {
                let window = bars::create_window(app, label)?;
                let hwnd = window.hwnd()?;
                appbar::strip_frame(hwnd);
                appbar::guard_frame(hwnd);
                appbar::make_non_activating(hwnd);
            }
        }
    }
    // The docks were placed before the widgets were known: they leave them room (or take it
    // back), then the widgets take their places beside them.
    for monitor in monitors {
        let bar = bar_of(monitor);
        if app.get_webview_window(&bar).is_none() {
            continue;
        }
        let room = room_beside_dock(app, config, monitor, monitor.id == primary_id);
        bars::make_room(app, monitor, room);
        bars::refresh_place(app, &bar);
    }
    for (label, _) in &kept {
        place(app, label);
    }
    Ok(())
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
    let mut changed = false;
    update(&app, window.label(), |item| {
        changed = (item.width - width).abs() >= 0.5;
        item.width = width;
    });
    if changed && let Some(item) = item(&app, window.label()) {
        // The dock first makes room (it may move), then the widgets take their places beside it.
        if item.place.anchor != WidgetAnchor::Free {
            let room = measured_room(&app, &item.bar).unwrap_or(0.0);
            bars::make_room(&app, &item.monitor, room);
            bars::refresh_place(&app, &item.bar);
        }
        dock_moved(&app, &item.bar);
    }
}

/// The monitor under `point` that has a dock, among `monitors`.
fn docked_monitor_at(
    app: &AppHandle,
    monitors: &[MonitorInfo],
    point: POINT,
) -> Option<MonitorInfo> {
    monitors
        .iter()
        .find(|monitor| {
            point.x >= monitor.x
                && point.x < monitor.x + monitor.width as i32
                && point.y >= monitor.y
                && point.y < monitor.y + monitor.height as i32
        })
        .filter(|monitor| bars::dock_line(app, &bar_of(monitor)).is_some())
        .cloned()
}

/// Puts the dragged widget `label` at `spot` in the store, the docks stuck to the same side of
/// its dock numbered again around it.
fn settle_spot(app: &AppHandle, label: &str, spot: Spot) {
    let state = app.state::<WidgetsState>();
    let Ok(mut items) = state.items.lock() else {
        return;
    };
    let Some(dragged) = items.get(label).cloned() else {
        return;
    };
    let mut others: Vec<(String, Piece)> = items
        .iter()
        .filter(|(other, item)| item.bar == dragged.bar && other.as_str() != label)
        .map(|(other, item)| (other.clone(), piece_of(item)))
        .collect();
    others.sort_by(|a, b| a.0.cmp(&b.0));
    let shapes: Vec<Piece> = others.iter().map(|(_, piece)| *piece).collect();
    let numbered = with_spot(&shapes, width_of(&dragged), spot);
    for ((other, _), piece) in others.iter().zip(&numbered) {
        if let Some(item) = items.get_mut(other) {
            item.place.rank = piece.rank;
        }
    }
    if let Some(item) = items.get_mut(label) {
        item.place = WidgetPlace {
            anchor: spot.anchor,
            rank: spot.rank,
            x: spot
                .x
                .map(|x| (f64::from(x - item.monitor.x) / item.monitor.scale_factor).round()),
        };
    }
}

/// Called when the pointer goes down on a widget dock: it follows the mouse along the dock line,
/// over to another monitor if the mouse goes there, until the button is released; then its
/// place is saved in `config.json`.
#[tauri::command]
pub fn start_widget_drag(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    let label = window.label().to_string();
    let Some(start) = item(&app, &label) else {
        return Ok(());
    };
    if start.dragging {
        return Ok(());
    }
    let (Some(cursor), Ok(position)) = (bars::cursor(), window.outer_position()) else {
        return Ok(());
    };
    let monitors = monitors::list(&app).map_err(|err| format!("{err:#}"))?;
    update(&app, &label, |item| item.dragging = true);
    // The visible widget starts after the shadow room of its window.
    let start_left = position.x + bars::shadow_space(start.monitor.scale_factor);
    let grab = cursor.x - start_left;
    std::thread::spawn(move || {
        let moved = drag(&app, &window, &label, &start, grab, start_left, &monitors);
        update(&app, &label, |item| item.dragging = false);
        let Some(end) = item(&app, &label) else {
            return;
        };
        if moved {
            if let Err(err) = save_drop(&app, &label, &start, &end) {
                crate::log_error!("cannot remember the widget position: {err:#}");
            }
        } else {
            // A plain click: back to its place, nothing to save.
            update(&app, &label, |item| item.place = start.place);
        }
        bars::refresh_place(&app, &end.bar);
        dock_moved(&app, &end.bar);
    });
    Ok(())
}

/// Moves the widget `label` with the mouse until the button is released and the motion has
/// settled. Returns whether it changed place (or monitor).
fn drag(
    app: &AppHandle,
    window: &WebviewWindow,
    label: &str,
    start: &Item,
    grab: i32,
    start_left: i32,
    monitors: &[MonitorInfo],
) -> bool {
    let mut monitor = start.monitor.clone();
    let mut bar = start.bar.clone();
    let first = piece_of(start);
    // Its rank as the drag counts them: from the dock outwards, from 0.
    let pieces = pieces_of(app, &bar, None);
    let shapes: Vec<Piece> = pieces.iter().map(|(_, piece)| *piece).collect();
    let rank = pieces
        .iter()
        .position(|(other, _)| other == label)
        .and_then(|index| {
            stack(&shapes, first.anchor)
                .iter()
                .position(|i| *i == index)
        })
        .unwrap_or(0) as u32;
    let mut spot = Spot {
        anchor: first.anchor,
        rank,
        x: first.x,
    };
    let mut target = start_left;
    // A spring moves the widget: snappy while it follows the pointer, with a small bounce
    // when it sticks to the dock. `shown` is fractional so the motion converges smoothly.
    let mut shown = f64::from(start_left);
    let mut velocity = 0.0_f64;
    let mut placed: Option<(i32, i32)> = None;
    let mut released: Option<Instant> = None;
    let mut last = Instant::now();
    let mut moved = false;
    loop {
        std::thread::sleep(Duration::from_millis(DRAG_FRAME_MS));
        let held = bars::left_button_down();
        let mut jumped = false;
        if held && let Some(cursor) = bars::cursor() {
            // Over another monitor with a dock: the widget goes onto that dock's line.
            if let Some(other) = docked_monitor_at(app, monitors, cursor)
                && other.id != monitor.id
            {
                let before = std::mem::replace(&mut bar, bar_of(&other));
                monitor = other;
                let visible = app
                    .get_webview_window(&bar)
                    .and_then(|dock| dock.hwnd().ok())
                    .is_some_and(appbar::is_shown);
                let (next_monitor, next_bar) = (monitor.clone(), bar.clone());
                update(app, label, |item| {
                    item.monitor = next_monitor;
                    item.bar = next_bar;
                    item.visible = visible;
                    item.place = WidgetPlace {
                        anchor: WidgetAnchor::Free,
                        x: None,
                        rank: 0,
                    };
                });
                spot = Spot {
                    anchor: WidgetAnchor::Free,
                    rank: 0,
                    x: Some(cursor.x - grab),
                };
                // Stored now: the choice below may keep this very spot.
                settle_spot(app, label, spot);
                // The dock it left takes back its room.
                bars::refresh_place(app, &before);
                dock_moved(app, &before);
                shown = f64::from(cursor.x - grab);
                velocity = 0.0;
                jumped = true;
                moved = true;
            }
            if let Some(line_dock) = bars::dock_line(app, &bar)
                && let Some(current) = item(app, label)
            {
                let others: Vec<Piece> = pieces_of(app, &bar, Some(label))
                    .into_iter()
                    .map(|(_, piece)| piece)
                    .collect();
                let (next, left) = choose(
                    &line_of(&monitor),
                    &|room| line_dock.rect(room),
                    &others,
                    width_of(&current),
                    cursor.x - grab,
                    spot,
                    scaled(MAGNET_LOGICAL, &monitor),
                );
                target = left;
                let restacked = (next.anchor, next.rank) != (spot.anchor, spot.rank);
                if next != spot {
                    spot = next;
                    settle_spot(app, label, next);
                }
                if restacked {
                    moved = true;
                    // The dock moves over for the stacks, and the other widgets make room.
                    bars::refresh_place(app, &bar);
                    dock_moved(app, &bar);
                }
            }
        } else if !held && released.is_none() {
            released = Some(Instant::now());
        }

        let dt = last.elapsed().as_secs_f64().min(0.03);
        last = Instant::now();
        let magnet = f64::from(scaled(MAGNET_LOGICAL, &monitor));
        // The bounce is only for the last few pixels of a snap: a long trip (to the other
        // side of the dock) glides without one.
        let far = (f64::from(target) - shown).abs() > magnet * 2.0;
        let (omega, zeta) = if spot.anchor == WidgetAnchor::Free || far {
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

        let scale = monitor.scale_factor;
        let Some(dock) = dock_rect(app, &bar, scale) else {
            break;
        };
        let left = shown.round() as i32;
        if placed != Some((left, dock.top))
            && let Some(current) = item(app, label)
            && let Ok(hwnd) = window.hwnd()
        {
            placed = Some((left, dock.top));
            // Not clamped: the bounce may briefly pass the stuck place.
            let rect = RECT {
                left,
                top: dock.top,
                right: left + width_of(&current),
                bottom: dock.bottom,
            };
            show_at(hwnd, scale, rect);
            if jumped {
                // Another DPI: Windows resizes the window on the way.
                show_at(hwnd, scale, rect);
            }
        }
        if !held && (settled || timed_out) {
            break;
        }
    }
    moved || (spot.anchor == WidgetAnchor::Free && target != start_left)
}

/// Saves where the widget dock `label` was dropped. Moved to another monitor, its widgets go
/// there (with their settings), and join the widgets already there.
fn save_drop(app: &AppHandle, label: &str, start: &Item, end: &Item) -> Result<()> {
    let monitors = monitors::list(app)?;
    let primary_id = monitors::primary_id(&monitors).unwrap_or_default();
    let mut config = Config::read(app)?;
    let (from, to) = (start.monitor.id.clone(), end.monitor.id.clone());
    let moved_kinds = end.context.widgets.clone();
    // Dropped on a monitor that already has widgets: it joins them.
    let mut merging = false;
    if from != to {
        let source = config.monitor(&from).widgets;
        let remaining: Vec<WidgetKind> = source
            .kinds(from == primary_id)
            .into_iter()
            .filter(|kind| !moved_kinds.contains(kind))
            .collect();
        let target = &mut config.monitors.entry(to.clone()).or_default().widgets;
        let mut kinds = target.kinds(to == primary_id);
        merging = !kinds.is_empty();
        if !merging {
            // A first dock on this monitor keeps its way: grouped or not.
            target.grouped = source.grouped;
        }
        for kind in &moved_kinds {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        // Their settings go with them.
        if target.weather.place.is_none() {
            target.weather.place = source.weather.place.clone();
        }
        if moved_kinds.contains(&WidgetKind::Timer) {
            target.timer = source.timer.clone();
        }
        if moved_kinds.contains(&WidgetKind::System) {
            target.system_meters = source.system_meters.clone();
            target.system_disk = source.system_disk.clone();
        }
        target.set_kinds(&kinds);
        config
            .monitors
            .entry(from.clone())
            .or_default()
            .widgets
            .set_kinds(&remaining);
    }

    // Every dock of the monitor it was dropped on: the stack it joined was numbered again.
    let docks: Vec<(bool, DockKey, WidgetPlace)> = {
        let state = app.state::<WidgetsState>();
        let items = state
            .items
            .lock()
            .map_err(|_| anyhow!("widgets state poisoned"))?;
        items
            .iter()
            .filter(|(_, item)| item.bar == end.bar)
            .map(|(other, item)| (other == label, item.key, item.place))
            .collect()
    };
    let target = &mut config.monitors.entry(to).or_default().widgets;
    for (dropped, key, place) in docks {
        match key {
            // The group already there keeps its place; the one dropped on it melts into it.
            DockKey::Group if target.grouped => {
                if !(dropped && merging) {
                    target.group = Some(place);
                }
            }
            DockKey::Single(kind) if !target.grouped => {
                target.places.insert(kind, place);
            }
            // A group dropped where the widgets are separate: its first widget takes the place.
            DockKey::Group => {
                if dropped && let Some(first) = moved_kinds.first() {
                    target.places.insert(*first, place);
                }
            }
            // A single widget dropped where they are grouped joins the group.
            DockKey::Single(_) => {}
        }
    }
    config.write(app)
}

/// The widget settings of a monitor, as the settings window shows them.
#[derive(Debug, Serialize)]
pub struct WidgetSettings {
    /// The widgets shown, in order.
    pub shown: Vec<WidgetKind>,
    pub grouped: bool,
    /// The city of the weather (that of another monitor if this one has none).
    pub place: Option<Place>,
    pub timer: TimerWidget,
    /// What the widget System shows, in order, and its drive (`None`: that of Windows).
    pub meters: Vec<SystemMeter>,
    pub disk: Option<String>,
    /// The column at the side of a landscape monitor.
    pub sidebar: SidebarConfig,
}

/// The widget settings of a monitor, for the settings window.
#[tauri::command]
pub fn get_widgets(app: AppHandle, monitor_id: String) -> Result<WidgetSettings, String> {
    let read = || -> Result<WidgetSettings> {
        let config = Config::read(&app)?;
        let primary =
            monitors::primary_id(&monitors::list(&app)?).as_deref() == Some(monitor_id.as_str());
        let widgets = config.monitor(&monitor_id).widgets;
        Ok(WidgetSettings {
            shown: widgets.kinds(primary),
            grouped: widgets.grouped,
            place: widgets.weather.place.clone().or_else(|| any_place(&config)),
            meters: widgets.meters(),
            disk: widgets.disk(),
            timer: widgets.timer,
            sidebar: widgets.sidebar,
        })
    };
    read().map_err(|err| format!("{err:#}"))
}

/// Sets which widgets a monitor shows (in order), whether they share one dock, the timer and
/// the figures of the widget System.
#[tauri::command]
pub fn save_widgets(
    app: AppHandle,
    monitor_id: String,
    shown: Vec<WidgetKind>,
    grouped: bool,
    timer: TimerWidget,
    meters: Vec<SystemMeter>,
    disk: Option<String>,
) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app)?;
        let widgets = &mut config.monitors.entry(monitor_id).or_default().widgets;
        widgets.set_kinds(&shown);
        widgets.grouped = grouped;
        widgets.timer = TimerWidget {
            enabled: widgets.timer.enabled,
            minutes: timer.minutes.clamp(1, 180),
            sound: timer.sound,
        };
        widgets.system_meters = Some(meters);
        widgets.system_disk = disk.as_deref().and_then(crate::config::drive_name);
        config.write(&app)
    };
    // The config watcher then updates the widget windows.
    save().map_err(|err| format!("{err:#}"))
}

/// Puts the widgets of a monitor in its sidebar, or back on the dock line, and chooses its edge.
#[tauri::command]
pub fn save_sidebar(
    app: AppHandle,
    monitor_id: String,
    sidebar: SidebarConfig,
) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app)?;
        config
            .monitors
            .entry(monitor_id)
            .or_default()
            .widgets
            .sidebar = sidebar;
        config.write(&app)
    };
    save().map_err(|err| format!("{err:#}"))
}

/// Sets the city of the weather of a monitor.
#[tauri::command]
pub fn save_weather_place(app: AppHandle, monitor_id: String, place: Place) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app)?;
        config
            .monitors
            .entry(monitor_id)
            .or_default()
            .widgets
            .weather
            .place = Some(place);
        config.write(&app)
    };
    save().map_err(|err| format!("{err:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A monitor 2000 px wide, used from 0 to 2000, with gaps of 20.
    const LINE: Line = Line {
        min: 0,
        max: 2000,
        gap: 20,
    };
    const MAGNET: i32 = 40;

    /// A dock 600 wide, centred at 700, pushed over to leave the room the widgets need.
    fn dock(room: (i32, i32)) -> RECT {
        let left = 700.clamp(
            LINE.min + room.0,
            (LINE.max - room.1 - 600).max(LINE.min + room.0),
        );
        RECT {
            left,
            top: 0,
            right: left + 600,
            bottom: 10,
        }
    }

    fn free() -> Spot {
        Spot {
            anchor: WidgetAnchor::Free,
            rank: 0,
            x: None,
        }
    }

    fn stuck(anchor: WidgetAnchor, rank: u32) -> Piece {
        Piece {
            width: 200,
            anchor,
            rank,
            x: None,
        }
    }

    fn go(others: &[Piece], width: i32, wanted: i32, current: Spot) -> (Spot, i32) {
        choose(&LINE, &dock, others, width, wanted, current, MAGNET)
    }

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
        // The dock is at 700..1300: right of it at 1320, left of it (200 wide) at 480.
        let (spot, left) = go(&[], 200, 1350, free());
        assert_eq!(
            (spot.anchor, spot.rank, left),
            (WidgetAnchor::Right, 0, 1320)
        );
        let (spot, left) = go(&[], 200, 450, free());
        assert_eq!((spot.anchor, left), (WidgetAnchor::Left, 480));
        // Once stuck, it holds up to twice the magnet.
        let right = Spot {
            anchor: WidgetAnchor::Right,
            rank: 0,
            x: None,
        };
        assert_eq!(go(&[], 200, 1390, right).0.anchor, WidgetAnchor::Right);
        let (spot, left) = go(&[], 200, 1410, right);
        assert_eq!((spot.anchor, left), (WidgetAnchor::Free, 1410));
    }

    #[test]
    fn never_overlaps_the_dock() {
        assert_eq!(go(&[], 200, 800, free()).0.anchor, WidgetAnchor::Left);
        assert_eq!(go(&[], 200, 1100, free()).0.anchor, WidgetAnchor::Right);
    }

    #[test]
    fn the_dock_moves_over_for_a_wide_widget() {
        // Too little room left of the dock for a 750 wide widget (it would start at -70): it
        // is offered all the same, the dock moving over for it. (It used to be stuck right.)
        let right = Spot {
            anchor: WidgetAnchor::Right,
            rank: 0,
            x: None,
        };
        let (spot, left) = go(&[], 750, 0, right);
        assert_eq!((spot.anchor, left), (WidgetAnchor::Left, 0));
        let pieces = with_spot(&[], 750, spot);
        assert_eq!(dock(room_of(&LINE, &pieces)).left, 770);
    }

    #[test]
    fn a_monitor_too_narrow_offers_no_place_on_the_dock() {
        // 1500 wide widget: neither side leaves it room beside a 600 wide dock on 2000 px.
        let (spot, _) = go(&[], 1500, 0, free());
        assert_eq!(spot.anchor, WidgetAnchor::Free);
    }

    #[test]
    fn docks_stack_on_a_side() {
        // One dock stuck right (1320..1520): the next one goes after it, or in front of it.
        let others = [stuck(WidgetAnchor::Right, 0)];
        let (spot, left) = go(&others, 100, 1550, free());
        assert_eq!(
            (spot.anchor, spot.rank, left),
            (WidgetAnchor::Right, 1, 1540)
        );
        let (spot, left) = go(&others, 100, 1310, free());
        assert_eq!(
            (spot.anchor, spot.rank, left),
            (WidgetAnchor::Right, 0, 1320)
        );
        // In front, it pushes the other one out.
        let pieces = with_spot(&others, 100, spot);
        assert_eq!(pieces[0].rank, 1);
        let lefts = arrange(&LINE, dock(room_of(&LINE, &pieces)), &pieces);
        assert_eq!(lefts, [1440, 1320]);
    }

    #[test]
    fn a_free_dock_keeps_clear_of_the_others() {
        let others = [Piece {
            width: 200,
            anchor: WidgetAnchor::Free,
            rank: 0,
            x: Some(1600),
        }];
        // Dropped onto it: pushed to the nearest room beside it.
        let (spot, left) = go(&others, 100, 1700, free());
        assert_eq!(spot.anchor, WidgetAnchor::Free);
        assert_eq!(left, 1820);
    }

    #[test]
    fn stacks_follow_the_dock_and_stay_on_the_monitor() {
        let pieces = [stuck(WidgetAnchor::Left, 0), stuck(WidgetAnchor::Left, 1)];
        // 700 - 20 - 200 = 480, then 480 - 20 - 200 = 260.
        assert_eq!(arrange(&LINE, dock((0, 0)), &pieces), [480, 260]);
        // A dock at the very left: the stack is pushed back onto the monitor.
        let far_left = RECT {
            left: 100,
            top: 0,
            right: 700,
            bottom: 10,
        };
        assert_eq!(arrange(&LINE, far_left, &pieces), [0, 0]);
    }
}
