//! One bar window per enabled monitor: creation, placement, removal, and the context
//! (monitor facts + user config) sent to each bar's frontend.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::config::{BarElement, BarPosition, Config, PinnedApp, WidgetKind, WindowsScope};
use crate::monitors::{self, MonitorInfo, Orientation};
use crate::{appbar, dock_target, fullscreen, theme, widgets};

// The dock floats: a rounded bar centred on its monitor, with free space below and on the
// sides. All sizes are logical pixels. The height comes from the theme (`--bar-height`,
// `--bar-height-portrait`, see `theme::look`); the corner radius is drawn by the page.
/// Free space between the dock and the native taskbar (or the screen edge).
const BAR_MARGIN_BOTTOM_LOGICAL: f64 = 20.0;
/// Free space kept above the dock: maximised windows stop this far from it.
const BAR_MARGIN_TOP_LOGICAL: f64 = 16.0;
/// Free space kept on each side of the dock at the most.
const BAR_SIDE_MARGIN_LOGICAL: f64 = 24.0;
/// Width before the frontend has measured its content.
const BAR_INITIAL_WIDTH_LOGICAL: f64 = 240.0;
/// How close to the centred place (logical pixels) the dock starts to magnetise to the middle.
const MAGNET_LOGICAL: f64 = 40.0;
/// Interval between two frames of a drag, in milliseconds.
const DRAG_FRAME_MS: u64 = 8;
/// Time constant of the eased motion while dragging, in seconds.
const DRAG_TAU: f64 = 0.045;
/// Time constant of the last few pixels when the dock settles, in seconds.
const SETTLE_TAU: f64 = 0.03;
/// Upper bound of the settle animation, in milliseconds.
const SETTLE_MAX_MS: u64 = 400;

/// Incremented by every drag: a drag loop stops as soon as another one starts.
static DRAG_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Label of the dock being dragged right now: a hidden dock must not slide away meanwhile.
static DRAGGING: Mutex<Option<String>> = Mutex::new(None);

/// Whether the dock `label` is being dragged by the mouse.
pub fn is_dragging(label: &str) -> bool {
    DRAGGING
        .lock()
        .map(|dragging| dragging.as_deref() == Some(label))
        .unwrap_or(false)
}

pub(crate) const LABEL_PREFIX: &str = "bar-";

/// What a bar's frontend needs to lay itself out. Mirrored by `BarContext` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BarContext {
    pub monitor_id: String,
    pub orientation: Orientation,
    pub scale_factor: f64,
    pub position: BarPosition,
    pub windows_scope: WindowsScope,
    pub elements: Vec<BarElement>,
    pub pinned: Vec<PinnedApp>,
    pub app_order: Vec<String>,
    pub max_apps: usize,
    /// Widest the dock may be on this monitor (logical pixels): past it, the page moves apps to
    /// its "more" button, or the window would cut the dock.
    pub max_width: f64,
    /// Hidden dock: the page plays its enter and exit animation on `dock-visible` events.
    pub auto_hide: bool,
    /// The album cover lights the glass around the media player.
    pub media_glow: bool,
    /// The widget Batteries is on this monitor: the dock leaves the device batteries to it.
    pub batteries_widget: bool,
}

/// Latest context and target rectangle (physical pixels) of every bar, by window label.
#[derive(Default)]
pub struct BarsState {
    contexts: Mutex<HashMap<String, BarContext>>,
    targets: Mutex<HashMap<String, Placement>>,
    /// Monitor and reserved strip of every bar, needed to re-place it when its width changes.
    layouts: Mutex<HashMap<String, Layout>>,
    /// Content width (logical pixels) reported by each bar's frontend.
    widths: Mutex<HashMap<String, f64>>,
    /// Last config that parsed correctly, used while `config.json` is invalid.
    config: Mutex<Config>,
    /// Bars registered with the shell as AppBars (a hidden dock is not one).
    registered: Mutex<HashSet<String>>,
    /// Hidden docks that are on screen right now (the mouse touched the bottom edge).
    revealed: Mutex<HashSet<String>>,
}

/// Where a bar window must be (physical pixels).
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub rect: RECT,
}

fn bar_height_logical(orientation: Orientation) -> f64 {
    let look = theme::look();
    match orientation {
        Orientation::Landscape => look.height_landscape,
        Orientation::Portrait => look.height_portrait,
    }
}

/// The space a bar owns on its monitor.
#[derive(Debug, Clone)]
struct Layout {
    monitor: MonitorInfo,
    /// Full-width strip the bar sits in (reserved with the AppBar API, unless `auto_hide`).
    strip: RECT,
    /// Hidden dock: nothing is reserved, and the bar shows only while revealed.
    auto_hide: bool,
    /// Horizontal place of the dock, in logical pixels from the centred place (see
    /// `MonitorConfig::dock_offset`). Kept here so a width change does not lose it.
    offset: f64,
    /// Room the widgets stuck to its left and right need (physical pixels), read just before
    /// placing: the dock stops there.
    room: (i32, i32),
}

/// Where a bar is on screen, for placing popups next to it.
pub struct BarGeometry {
    /// The visible dock (without the shadow room of its window), physical pixels.
    pub rect: RECT,
    pub scale: f64,
    /// The monitor rectangle, physical pixels.
    pub monitor: RECT,
    pub monitor_id: String,
}

pub fn geometry(app: &AppHandle, label: &str) -> Option<BarGeometry> {
    let state = app.state::<BarsState>();
    let window = state.targets.lock().ok()?.get(label)?.rect;
    let layout = state.layouts.lock().ok()?.get(label)?.clone();
    Some(BarGeometry {
        // The visible dock, without the shadow room of its window.
        rect: inset(window, shadow_space(layout.monitor.scale_factor)),
        scale: layout.monitor.scale_factor,
        monitor: monitor_rect(&layout.monitor),
        monitor_id: layout.monitor.id,
    })
}

/// Top of the strip the dock of the monitor `monitor_id` sits in (physical pixels), `None` if
/// that monitor has no dock. A sidebar stops above it.
pub fn strip_top(app: &AppHandle, monitor_id: &str) -> Option<i32> {
    let label = format!("{LABEL_PREFIX}{monitor_id}");
    let state = app.state::<BarsState>();
    let layouts = state.layouts.lock().ok()?;
    layouts.get(&label).map(|layout| layout.strip.top)
}

/// Whether the bar `label` is a hidden dock.
pub fn is_auto_hide(app: &AppHandle, label: &str) -> bool {
    app.state::<BarsState>()
        .layouts
        .lock()
        .map(|layouts| layouts.get(label).is_some_and(|layout| layout.auto_hide))
        .unwrap_or(false)
}

/// Labels of the bars that are hidden docks.
pub fn auto_hide_labels(app: &AppHandle) -> Vec<String> {
    app.state::<BarsState>()
        .layouts
        .lock()
        .map(|layouts| {
            layouts
                .iter()
                .filter(|(_, layout)| layout.auto_hide)
                .map(|(label, _)| label.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the hidden dock `label` is on screen.
pub fn is_revealed(app: &AppHandle, label: &str) -> bool {
    app.state::<BarsState>()
        .revealed
        .lock()
        .map(|set| set.contains(label))
        .unwrap_or(false)
}

/// Records that the hidden dock `label` is on screen or not (no window change).
pub fn set_revealed(app: &AppHandle, label: &str, revealed: bool) {
    if let Ok(mut set) = app.state::<BarsState>().revealed.lock() {
        if revealed {
            set.insert(label.to_string());
        } else {
            set.remove(label);
        }
    }
}

/// How long the page takes to play the exit animation of a hidden dock, before the window is
/// really hidden.
const HIDE_ANIMATION: Duration = Duration::from_millis(320);
/// Time given to the page to paint its hidden state, before it plays the enter animation.
const SHOW_DELAY: Duration = Duration::from_millis(40);

/// Shows a hidden dock, at its usual place, with its enter animation.
pub fn reveal(app: &AppHandle, label: &str) {
    set_revealed(app, label, true);
    let (handle, label) = (app.clone(), label.to_string());
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(&label) {
            let _ = apply_layout(&handle, &window);
        }
        std::thread::spawn(move || {
            std::thread::sleep(SHOW_DELAY);
            let _ = handle.emit_to(label.as_str(), "dock-visible", true);
            // Its widgets play the same enter animation.
            widgets::emit_visible(&handle, &label, true);
        });
    });
}

/// Hides a hidden dock again: the page plays its exit animation (unless `animate` is false),
/// then the window is hidden, unless the dock was revealed again meanwhile.
pub fn conceal(app: &AppHandle, label: &str, animate: bool) {
    set_revealed(app, label, false);
    let _ = app.emit_to(label, "dock-visible", false);
    widgets::emit_visible(app, label, false);
    let (handle, label) = (app.clone(), label.to_string());
    std::thread::spawn(move || {
        if animate {
            std::thread::sleep(HIDE_ANIMATION);
        }
        if is_revealed(&handle, &label) {
            return;
        }
        let target = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if let Some(hwnd) = target
                .get_webview_window(&label)
                .and_then(|window| window.hwnd().ok())
            {
                appbar::hide_window(hwnd);
            }
            widgets::follow_dock(&target, &label, false);
        });
    });
}

/// Saves the pinned apps and their order in `config.json`, and updates every bar right away
/// (the file watcher would only do it after its debounce). They are the same on every dock
/// (maintainer's choice): stored with the main monitor, whichever dock changed them.
#[tauri::command]
pub fn set_apps(
    app: AppHandle,
    monitor_id: String,
    pinned: Vec<PinnedApp>,
    app_order: Vec<String>,
    state: tauri::State<'_, BarsState>,
) -> Result<(), String> {
    let _ = monitor_id; // any dock: the apps are shared
    let mut config = Config::read(&app).map_err(|err| format!("{err:#}"))?;
    let monitors = monitors::list(&app).map_err(|err| format!("{err:#}"))?;
    let primary_id = monitors::primary_id(&monitors).unwrap_or_default();
    let entry = config.monitors.entry(primary_id).or_default();
    entry.pinned = pinned.clone();
    entry.app_order = app_order.clone();
    config.write(&app).map_err(|err| format!("{err:#}"))?;
    if let Ok(mut last_valid) = state.config.lock() {
        *last_valid = config;
    }

    let updated: Vec<(String, BarContext)> = state
        .contexts
        .lock()
        .map(|mut contexts| {
            contexts
                .iter_mut()
                .map(|(label, context)| {
                    context.pinned = pinned.clone();
                    context.app_order = app_order.clone();
                    (label.clone(), context.clone())
                })
                .collect()
        })
        .unwrap_or_default();
    for (label, context) in updated {
        let _ = app.emit_to(label.as_str(), "bar-context", context);
    }
    Ok(())
}

/// The apps pinned on a bar and their order (empty if the bar is unknown).
pub fn pinned_apps(app: &AppHandle, label: &str) -> (Vec<PinnedApp>, Vec<String>) {
    app.state::<BarsState>()
        .contexts
        .lock()
        .ok()
        .and_then(|contexts| {
            contexts
                .get(label)
                .map(|context| (context.pinned.clone(), context.app_order.clone()))
        })
        .unwrap_or_default()
}

/// Frontend asks for its own context at start-up (events only cover later changes).
#[tauri::command]
pub fn bar_context(
    window: WebviewWindow,
    state: tauri::State<'_, BarsState>,
) -> Option<BarContext> {
    state.contexts.lock().ok()?.get(window.label()).cloned()
}

pub fn monitor_rect(m: &MonitorInfo) -> RECT {
    RECT {
        left: m.x,
        top: m.y,
        right: m.x + m.width as i32,
        bottom: m.y + m.height as i32,
    }
}

pub(crate) fn create_window(app: &AppHandle, label: &str) -> Result<WebviewWindow> {
    Ok(WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title("WindDock")
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()?)
}

/// Reserves the strip for `window` on its monitor (unless it is a hidden dock, which reserves
/// nothing), then places the dock inside it.
fn dock(
    app: &AppHandle,
    window: &WebviewWindow,
    monitor: &MonitorInfo,
    auto_hide: bool,
    offset: f64,
) -> Result<()> {
    let hwnd = window.hwnd()?;
    let label = window.label().to_string();
    appbar::strip_frame(hwnd);
    let scale = monitor.scale_factor;
    let bar_height = bar_height_logical(monitor.orientation);
    let strip_height =
        ((bar_height + BAR_MARGIN_TOP_LOGICAL + BAR_MARGIN_BOTTOM_LOGICAL) * scale).round() as i32;
    // Registered once (repeating REMOVE + NEW makes the shell shuffle the other bars); a
    // hidden dock gives its strip back to the desktop.
    let was_registered = app
        .state::<BarsState>()
        .registered
        .lock()
        .map(|mut set| {
            if auto_hide {
                set.remove(&label)
            } else {
                !set.insert(label.clone())
            }
        })
        .unwrap_or(false);
    let strip = if auto_hide {
        if was_registered {
            appbar::unregister(hwnd);
        }
        appbar::bottom_strip(monitor_rect(monitor), strip_height)
    } else {
        if !was_registered {
            appbar::register(hwnd)?;
        }
        appbar::reserve_bottom(hwnd, monitor_rect(monitor), strip_height)
    };
    if let Ok(mut layouts) = app.state::<BarsState>().layouts.lock() {
        layouts.insert(
            label,
            Layout {
                monitor: monitor.clone(),
                strip,
                auto_hide,
                offset,
                room: (0, 0),
            },
        );
    }
    apply_layout(app, window)
}

/// Size and horizontal limits of a dock, in physical pixels.
#[derive(Debug, Clone, Copy)]
struct DockMetrics {
    width: i32,
    height: i32,
    /// Left edge when the dock is exactly centred on its monitor.
    centred: i32,
    /// Leftmost and rightmost places the dock may take (the side margin stays free).
    left_min: i32,
    left_max: i32,
}

/// Room left around the dock inside its window for its drop shadow, physical pixels.
pub fn shadow_space(scale: f64) -> i32 {
    (theme::look().shadow_space * scale).round() as i32
}

/// Widest a dock may be on `monitor`, in logical pixels: the side margins stay free, and `room`
/// for the widgets stuck to it (both sides together): a wide dock moves over to leave it to them
/// (`dock_metrics`), a narrower one stays centred.
fn max_dock_width(monitor: &MonitorInfo, room: f64) -> f64 {
    f64::from(monitor.width) / monitor.scale_factor - 2.0 * BAR_SIDE_MARGIN_LOGICAL - room
}

/// A widget of `monitor` changed width: its dock may show more or fewer apps.
pub fn make_room(app: &AppHandle, monitor: &MonitorInfo, room: f64) {
    let label = format!("{LABEL_PREFIX}{}", monitor.id);
    let max_width = max_dock_width(monitor, room);
    let updated = app
        .state::<BarsState>()
        .contexts
        .lock()
        .ok()
        .and_then(|mut contexts| {
            let context = contexts.get_mut(&label)?;
            if (context.max_width - max_width).abs() < 0.5 {
                return None;
            }
            context.max_width = max_width;
            Some(context.clone())
        });
    if let Some(context) = updated {
        let _ = app.emit_to(label.as_str(), "bar-context", context);
    }
}

/// The widgets of the dock `label` changed (added, removed, resized): the dock shifts if they
/// need the room, or takes back its place. Not while it is dragged nor under a full-screen
/// window: the next placement takes them into account anyway.
pub fn refresh_place(app: &AppHandle, label: &str) {
    if is_dragging(label) || fullscreen::is_covered(label) {
        return;
    }
    if let Some(window) = app.get_webview_window(label)
        && let Err(err) = apply_layout(app, &window)
    {
        crate::log_error!("cannot move the bar: {err:#}");
    }
}

/// A horizontal place measured by a dock page (from the left of its window, logical pixels)
/// as measured from the left of the visible dock, which is what `geometry` gives.
pub fn dock_x(page_x: f64) -> f64 {
    page_x - theme::look().shadow_space
}

/// The visible dock inside its window rectangle (the window holds the shadow around it).
fn inset(rect: RECT, space: i32) -> RECT {
    RECT {
        left: rect.left + space,
        top: rect.top + space,
        right: rect.right - space,
        bottom: rect.bottom - space,
    }
}

/// Size and limits of the dock WINDOW: the visible dock plus the shadow room on every side.
fn dock_metrics(layout: &Layout, logical_width: f64) -> DockMetrics {
    let scale = layout.monitor.scale_factor;
    let shadow = shadow_space(scale);
    let monitor_width = layout.monitor.width as i32;
    let max_width = monitor_width - (2.0 * BAR_SIDE_MARGIN_LOGICAL * scale).round() as i32;
    let width = ((logical_width * scale).round() as i32).clamp(1, max_width.max(1)) + 2 * shadow;
    let height =
        (bar_height_logical(layout.monitor.orientation) * scale).round() as i32 + 2 * shadow;
    let margin = (BAR_SIDE_MARGIN_LOGICAL * scale).round() as i32;
    let left_min = layout.monitor.x + margin + layout.room.0 - shadow;
    let left_max =
        (layout.monitor.x + monitor_width - width - margin - layout.room.1 + shadow).max(left_min);
    let centred = (layout.monitor.x + (monitor_width - width) / 2).clamp(left_min, left_max);
    DockMetrics {
        width,
        height,
        centred,
        left_min,
        left_max,
    }
}

/// The dock rectangle when its left edge is at `left` (clamped to the monitor).
fn dock_rect_at(layout: &Layout, logical_width: f64, left: i32) -> RECT {
    let metrics = dock_metrics(layout, logical_width);
    let left = left.clamp(metrics.left_min, metrics.left_max);
    let scale = layout.monitor.scale_factor;
    let bottom = layout.strip.bottom - (BAR_MARGIN_BOTTOM_LOGICAL * scale).round() as i32
        + shadow_space(scale);
    RECT {
        left,
        top: bottom - metrics.height,
        right: left + metrics.width,
        bottom,
    }
}

/// What decides where a dock goes, frozen, to work out where it would be if the widgets
/// beside it needed more or less room: the dock moves over to leave it to them.
pub struct DockLine {
    layout: Layout,
    logical_width: f64,
}

impl DockLine {
    /// The visible dock (without the shadow room of its window) when the widgets stuck to its
    /// left and right need `room` (physical pixels, gaps included).
    pub fn rect(&self, room: (i32, i32)) -> RECT {
        let layout = Layout {
            room,
            ..self.layout.clone()
        };
        let space = shadow_space(layout.monitor.scale_factor);
        inset(dock_rect(&layout, self.logical_width, layout.offset), space)
    }
}

/// The dock `label` as it is laid out, `None` if there is no such dock.
pub fn dock_line(app: &AppHandle, label: &str) -> Option<DockLine> {
    let state = app.state::<BarsState>();
    let layout = state.layouts.lock().ok()?.get(label).cloned()?;
    let logical_width = state
        .widths
        .lock()
        .ok()?
        .get(label)
        .copied()
        .unwrap_or(BAR_INITIAL_WIDTH_LOGICAL);
    Some(DockLine {
        layout,
        logical_width,
    })
}

/// The dock rectangle for a horizontal offset (logical pixels from the centred place).
fn dock_rect(layout: &Layout, logical_width: f64, offset: f64) -> RECT {
    let metrics = dock_metrics(layout, logical_width);
    let shift = (offset * layout.monitor.scale_factor).round() as i32;
    dock_rect_at(layout, logical_width, metrics.centred + shift)
}

/// Computes the dock rectangle (as wide as its content, at its remembered place) and moves
/// the window there. Placed twice: moving a window to a monitor with another DPI makes
/// Windows resize it, the second pass fixes that.
fn apply_layout(app: &AppHandle, window: &WebviewWindow) -> Result<()> {
    let state = app.state::<BarsState>();
    let label = window.label().to_string();
    let layout = state
        .layouts
        .lock()
        .map_err(|_| anyhow::anyhow!("layouts poisoned"))?
        .get(&label)
        .cloned()
        .with_context(|| format!("no layout for {label}"))?;
    let logical_width = state
        .widths
        .lock()
        .map_err(|_| anyhow::anyhow!("widths poisoned"))?
        .get(&label)
        .copied()
        .unwrap_or(BAR_INITIAL_WIDTH_LOGICAL);
    let layout = Layout {
        room: widgets::stuck_room(app, &label),
        ..layout
    };

    let placement = Placement {
        rect: dock_rect(&layout, logical_width, layout.offset),
    };

    // The target is recorded first: `keep_in_place` compares against it while we move.
    if let Ok(mut targets) = state.targets.lock() {
        targets.insert(label, placement);
    }
    let hwnd = window.hwnd()?;
    let show = !layout.auto_hide || is_revealed(app, window.label());
    appbar::place_window(hwnd, placement, show)?;
    appbar::place_window(hwnd, placement, show)?;
    widgets::follow_dock(app, window.label(), show);
    // A bar that became a hidden dock (the setting was just turned on) is still on screen:
    // it leaves with its exit animation.
    if !show && appbar::is_shown(hwnd) {
        conceal(app, window.label(), true);
    }
    Ok(())
}

/// The dock being dragged by the mouse.
struct Drag {
    app: AppHandle,
    window: WebviewWindow,
    layout: Layout,
    /// Content width of the dock, in logical pixels: it does not change during a drag.
    logical_width: f64,
}

impl Drag {
    /// Physical left edge of the dock when it is exactly centred on its monitor.
    fn centred(&self) -> i32 {
        dock_metrics(&self.layout, self.logical_width).centred
    }

    /// Leftmost and rightmost left edges the dock may take (the side margin stays free).
    fn limits(&self) -> (i32, i32) {
        let metrics = dock_metrics(&self.layout, self.logical_width);
        (metrics.left_min, metrics.left_max)
    }

    /// Puts the left edge of the dock at `left` (physical pixels) and records the new target,
    /// so `keep_in_place` does not pull it back to the old place.
    fn place(&self, left: i32) {
        let rect = dock_rect_at(&self.layout, self.logical_width, left);
        if let Ok(mut targets) = self.app.state::<BarsState>().targets.lock() {
            targets.insert(self.window.label().to_string(), Placement { rect });
        }
        if let Ok(hwnd) = self.window.hwnd() {
            let _ = appbar::place_window(hwnd, Placement { rect }, true);
        }
        // Widgets stuck to the dock follow it.
        widgets::follow_dock(&self.app, self.window.label(), true);
    }
}

/// Follows the mouse until the left button is released, then eases the dock to its final place
/// (it sticks to the middle when dropped near it). Returns the horizontal offset it ended on,
/// in logical pixels from the centred place.
///
/// The window is moved from this thread, not by the page: the dock slides under the pointer, so
/// the webview's own coordinates would drift away from the cursor.
fn drag_loop(drag: &Drag, generation: u64, grab_cursor: i32, start_left: i32) -> Option<f64> {
    let scale = drag.layout.monitor.scale_factor;
    // Distance between the cursor and the left edge of the dock when the mouse grabbed it.
    let grab = grab_cursor - start_left;
    let (left_min, left_max) = drag.limits();
    let centred = drag.centred();
    let magnet = (MAGNET_LOGICAL * scale).round() as i32;

    // Left edge of the dock: where it should go, and where it is (fractional, so the easing
    // really converges instead of stalling on a rounded pixel).
    let mut target = f64::from(start_left);
    let mut shown = f64::from(start_left);
    let mut placed = i32::MIN;
    // Hysteresis: once the dock sticks to the middle it stays until the pointer really leaves.
    let mut magnetised = (start_left - centred).abs() <= magnet;
    let mut released: Option<Instant> = None;
    let mut last = Instant::now();
    // The frame that marks the middle: shown while the dock is away from it, hidden once the
    // dock sits on it (the dock then takes its place).
    let centred_rect = inset(
        dock_rect(&drag.layout, drag.logical_width, 0.0),
        shadow_space(scale),
    );
    let mut frame_shown = false;

    loop {
        let left = shown.round() as i32;
        if placed != left {
            drag.place(left);
            placed = left;
        }
        std::thread::sleep(Duration::from_millis(DRAG_FRAME_MS));
        if DRAG_GENERATION.load(Ordering::SeqCst) != generation {
            dock_target::show(&drag.app, None);
            return None;
        }
        let Some(cursor) = cursor_x() else { break };
        let dt = last.elapsed().as_secs_f64().min(0.1);
        last = Instant::now();

        let held = left_button_down();
        if held {
            released = None;
            let wanted = (cursor - grab).clamp(left_min, left_max);
            let distance = (wanted - centred).abs();
            magnetised = if magnetised {
                distance <= magnet * 2
            } else {
                distance <= magnet
            };
            target = f64::from(if magnetised { centred } else { wanted });
        } else if released.is_none() {
            released = Some(Instant::now());
        }

        // Placed before the dock, so that the dock stays above it when they overlap.
        let want_frame = !magnetised;
        if want_frame != frame_shown {
            frame_shown = want_frame;
            dock_target::show(&drag.app, frame_shown.then_some(centred_rect));
            // A window that is just shown goes on top of the other topmost ones: put the dock
            // back above it.
            if frame_shown {
                drag.place(left);
            }
        }

        let tau = if held { DRAG_TAU } else { SETTLE_TAU };
        let step = 1.0 - (-dt / tau).exp();
        shown += (target - shown) * step;
        if !held && (target - shown).abs() < 0.5 {
            shown = target;
        }

        let settled = (target - shown).abs() < 0.5;
        let timed_out =
            released.is_some_and(|at| at.elapsed() > Duration::from_millis(SETTLE_MAX_MS));
        if !held && (settled || timed_out) {
            break;
        }
    }
    if frame_shown {
        dock_target::show(&drag.app, None);
    }
    drag.place(shown.round() as i32);
    Some((shown - f64::from(centred)) / scale)
}

/// Reads the horizontal position of the mouse cursor, in physical pixels.
pub(crate) fn cursor_x() -> Option<i32> {
    cursor().map(|point| point.x)
}

/// Reads the position of the mouse cursor, in physical pixels.
pub(crate) fn cursor() -> Option<POINT> {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer for the duration of the call.
    unsafe { GetCursorPos(&mut point).ok()? };
    Some(point)
}

/// Whether the left mouse button is held down right now.
pub(crate) fn left_button_down() -> bool {
    // SAFETY: a plain read of the state of one key; the high bit tells it is pressed.
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 }
}

/// Remembers where the dock of `monitor_id` was dropped, in `config.json`. A file that does not
/// parse is left untouched: the dock then keeps its place for this session only.
fn save_dock_offset(app: &AppHandle, monitor_id: &str, offset: f64) {
    let mut config = match Config::read(app) {
        Ok(config) => config,
        Err(err) => {
            crate::log_error!("cannot remember the dock position: {err:#}");
            return;
        }
    };
    let offset = if offset.abs() < 0.5 { 0.0 } else { offset };
    let entry = config.monitors.entry(monitor_id.to_string()).or_default();
    if (entry.dock_offset - offset).abs() < 0.5 {
        return;
    }
    entry.dock_offset = offset;
    if let Err(err) = config.write(app) {
        crate::log_error!("cannot remember the dock position: {err:#}");
    }
}

/// Called when the pointer goes down on a separator: the dock follows the mouse until the
/// button is released, then stays where it was dropped (or slides to the middle).
#[tauri::command]
pub fn start_dock_drag(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    let label = window.label().to_string();
    let state = app.state::<BarsState>();
    let layout = state
        .layouts
        .lock()
        .map_err(|_| "bars state poisoned".to_string())?
        .get(&label)
        .cloned()
        .ok_or_else(|| format!("no layout for {label}"))?;
    // A dock that is not on screen cannot be grabbed.
    if layout.auto_hide && !is_revealed(&app, &label) {
        return Ok(());
    }
    let Some(start_left) = window.outer_position().ok().map(|position| position.x) else {
        return Err("cannot read the dock position".into());
    };
    let Some(grab_cursor) = cursor_x() else {
        return Ok(());
    };
    let logical_width = state
        .widths
        .lock()
        .map_err(|_| "bars state poisoned".to_string())?
        .get(&label)
        .copied()
        .unwrap_or(BAR_INITIAL_WIDTH_LOGICAL);

    let generation = DRAG_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    if let Ok(mut dragging) = DRAGGING.lock() {
        *dragging = Some(label.clone());
    }
    let monitor_id = layout.monitor.id.clone();
    let drag = Drag {
        app: app.clone(),
        window: window.clone(),
        layout: Layout {
            room: widgets::stuck_room(&app, &label),
            ..layout
        },
        logical_width,
    };
    std::thread::spawn(move || {
        let offset = drag_loop(&drag, generation, grab_cursor, start_left);
        if let Ok(mut dragging) = DRAGGING.lock() {
            *dragging = None;
        }
        let _ = drag.app.emit_to(label.as_str(), "dock-drag-end", ());
        let Some(offset) = offset else { return };
        if let Ok(mut layouts) = drag.app.state::<BarsState>().layouts.lock()
            && let Some(entry) = layouts.get_mut(&label)
        {
            entry.offset = offset;
        }
        save_dock_offset(&drag.app, &monitor_id, offset);
    });
    Ok(())
}

/// The frontend reports how wide its content is, so the dock hugs it.
#[tauri::command]
pub fn set_bar_width(window: WebviewWindow, width: f64, state: tauri::State<'_, BarsState>) {
    if !width.is_finite() || width <= 0.0 {
        return;
    }
    let changed = state
        .widths
        .lock()
        .map(|mut widths| {
            let old = widths.insert(window.label().to_string(), width);
            old.is_none_or(|old| (old - width).abs() >= 0.5)
        })
        .unwrap_or(false);
    if changed && let Err(err) = apply_layout(window.app_handle(), &window) {
        crate::log_error!("cannot resize the bar: {err:#}");
    }
}

/// Brings the bar windows in line with the monitors that exist and the config:
/// removes bars of unplugged or disabled monitors, then creates missing bars and
/// re-places the others. Removal comes first: changing the AppBar set makes the shell
/// move the remaining bars, so they must be placed last.
pub fn reconcile(app: &AppHandle) -> Result<()> {
    let state = app.state::<BarsState>();
    let config = match Config::read(app) {
        Ok(config) => {
            crate::config_issues::report(app, "config", None);
            if let Ok(mut last_valid) = state.config.lock() {
                *last_valid = config.clone();
            }
            config
        }
        Err(err) => {
            // Keep what worked: a typo while editing must not make the bars vanish.
            crate::log_error!("{err:#}: keeping the last valid configuration");
            crate::config_issues::report(app, "config", Some(format!("{err:#}")));
            state.config.lock().map(|c| c.clone()).unwrap_or_default()
        }
    };

    let mut wanted = Vec::new();
    let monitor_list = monitors::list(app)?;
    let primary_id = monitors::primary_id(&monitor_list).unwrap_or_default();
    for monitor in monitor_list.clone() {
        let settings = config.monitor_for(&monitor.id, &primary_id);
        if !settings.enabled {
            continue;
        }
        let context = BarContext {
            monitor_id: monitor.id.clone(),
            orientation: monitor.orientation,
            scale_factor: monitor.scale_factor,
            position: settings.position,
            windows_scope: settings.windows_scope,
            elements: settings.elements_or_default(monitor.orientation),
            pinned: settings.pinned.clone(),
            app_order: settings.app_order.clone(),
            max_apps: settings.max_apps,
            // The dock leaves room to the widgets stuck to it.
            max_width: max_dock_width(
                &monitor,
                widgets::room_beside_dock(app, &config, &monitor, monitor.id == primary_id),
            ),
            auto_hide: settings.auto_hide,
            media_glow: settings.media_glow,
            batteries_widget: config
                .monitor(&monitor.id)
                .widgets
                .kinds(monitor.id == primary_id)
                .contains(&WidgetKind::Batteries),
        };
        wanted.push((
            format!("{LABEL_PREFIX}{}", monitor.id),
            monitor,
            context,
            settings.auto_hide,
            settings.dock_offset,
        ));
    }
    let wanted_labels: HashSet<&str> = wanted.iter().map(|(label, ..)| label.as_str()).collect();

    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX) && !wanted_labels.contains(label.as_str()) {
            if let Ok(mut targets) = state.targets.lock() {
                targets.remove(&label);
            }
            if let Ok(mut layouts) = state.layouts.lock() {
                layouts.remove(&label);
            }
            if let Ok(mut widths) = state.widths.lock() {
                widths.remove(&label);
            }
            if let Ok(mut contexts) = state.contexts.lock() {
                contexts.remove(&label);
            }
            if let Ok(mut set) = state.registered.lock() {
                set.remove(&label);
            }
            set_revealed(app, &label, false);
            if let Ok(hwnd) = window.hwnd() {
                appbar::unregister(hwnd);
            }
            window.destroy()?;
        }
    }

    for (label, monitor, context, auto_hide, offset) in &wanted {
        state
            .contexts
            .lock()
            .map_err(|_| anyhow::anyhow!("bars state poisoned"))?
            .insert(label.clone(), context.clone());

        match app.get_webview_window(label) {
            Some(window) => {
                dock(app, &window, monitor, *auto_hide, *offset)?;
                // `emit_to`, not `emit`: a plain emit reaches every bar and the last one wins.
                window.emit_to(label.as_str(), "bar-context", context)?;
            }
            None => {
                let window =
                    create_window(app, label).with_context(|| format!("cannot create {label}"))?;
                appbar::guard_frame(window.hwnd()?);
                appbar::make_non_activating(window.hwnd()?);
                dock(app, &window, monitor, *auto_hide, *offset)?;
            }
        }
    }
    // Sidebars stop above the dock strips, and widgets sit on the dock line: placed once the
    // docks are.
    crate::sidebar::reconcile(app, &config, &monitor_list, &primary_id)?;
    widgets::reconcile(app, &config, &monitor_list, &primary_id)?;
    Ok(())
}

/// Puts a bar back on its target rectangle if something else (the shell, a display
/// change) moved or resized it. Bounded, so a fight with the shell cannot spin.
pub fn keep_in_place(window: &tauri::Window) {
    static BURST: Mutex<Option<(Instant, u32)>> = Mutex::new(None);

    let Some(placement) = window
        .state::<BarsState>()
        .targets
        .lock()
        .ok()
        .and_then(|targets| targets.get(window.label()).copied())
    else {
        return;
    };
    // A hidden dock that is not on screen has nothing to keep in place.
    let app = window.app_handle();
    if is_auto_hide(app, window.label()) && !is_revealed(app, window.label()) {
        return;
    }
    let target = placement.rect;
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
        let _ = appbar::place_window(hwnd, placement, true);
    }
}

/// Debounced `reconcile` on the main thread: Windows sends a burst of display
/// messages while monitors change, we only act once the burst is over.
pub fn schedule_reconcile(app: &AppHandle) {
    static PENDING: AtomicBool = AtomicBool::new(false);
    if PENDING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        PENDING.store(false, Ordering::SeqCst);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Err(err) = reconcile(&handle) {
                crate::log_error!("cannot update the bars: {err:#}");
            }
        });
    });
}

/// Gives every reserved screen strip back to the desktop (docks and sidebars).
pub fn unregister_all(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if (label.starts_with(LABEL_PREFIX) || crate::sidebar::is_sidebar(&label))
            && let Ok(hwnd) = window.hwnd()
        {
            appbar::unregister(hwnd);
        }
    }
}

/// Puts a bar back on its place and shows it (after it was hidden for a full-screen window).
pub fn show_bar(app: &AppHandle, window: &WebviewWindow) -> Result<()> {
    apply_layout(app, window)
}

/// Brings the dock `label` and its widgets up over the Start screen, showing them if they were
/// hidden (hidden dock, or a full-screen window on the monitor).
pub fn show_over_start(app: &AppHandle, label: &str) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    if is_auto_hide(app, label) {
        if !is_revealed(app, label) {
            reveal(app, label);
        }
    } else if fullscreen::is_covered(label) {
        let _ = show_bar(app, &window);
        widgets::follow_dock(app, label, true);
    }
    raise(app, label);
}

/// Puts the dock `label` and its widgets above the other topmost windows.
pub fn raise(app: &AppHandle, label: &str) {
    if let Some(hwnd) = app
        .get_webview_window(label)
        .and_then(|window| window.hwnd().ok())
    {
        appbar::raise_window(hwnd);
    }
    widgets::raise(app, label);
}

/// Label of the bar on the monitor the mouse cursor is on (any bar if there is no match).
pub fn bar_under_cursor(app: &AppHandle) -> Option<String> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer for the duration of the call.
    let known = unsafe { GetCursorPos(&mut point).is_ok() };
    let mut fallback = None;
    for (label, _) in app.webview_windows() {
        if !is_bar(&label) {
            continue;
        }
        if known
            && let Some(geometry) = geometry(app, &label)
            && point.x >= geometry.monitor.left
            && point.x < geometry.monitor.right
            && point.y >= geometry.monitor.top
            && point.y < geometry.monitor.bottom
        {
            return Some(label);
        }
        fallback.get_or_insert(label);
    }
    fallback
}

pub fn is_bar(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(room: (i32, i32)) -> Layout {
        Layout {
            monitor: MonitorInfo {
                id: "display1".into(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                scale_factor: 1.0,
                orientation: Orientation::Landscape,
            },
            strip: RECT {
                left: 0,
                top: 1000,
                right: 1920,
                bottom: 1080,
            },
            auto_hide: false,
            offset: 0.0,
            room,
        }
    }

    #[test]
    fn the_widest_dock_and_its_widgets_share_the_monitor() {
        let room = 380.0;
        let layout = layout((0, room as i32));
        let widest = max_dock_width(&layout.monitor, room);
        // It moves over to the left instead of staying centred, and the widgets fit.
        let rect = dock_rect(&layout, widest, 0.0);
        let margin = BAR_SIDE_MARGIN_LOGICAL as i32;
        assert_eq!(rect.left + shadow_space(1.0), margin);
        assert_eq!(rect.right - shadow_space(1.0), 1920 - margin - 380);
        // A dock narrow enough stays in the middle.
        let narrow = dock_rect(&layout, 800.0, 0.0);
        assert_eq!(narrow.left + narrow.right, 1920);
    }

    #[test]
    fn the_dock_stops_before_a_stuck_widget_leaves_the_monitor() {
        let margin = BAR_SIDE_MARGIN_LOGICAL as i32;
        // Dragged far left, with a widget needing 200 px on that side.
        let rect = dock_rect_at(&layout((200, 0)), 800.0, -10_000);
        assert_eq!(rect.left + shadow_space(1.0), margin + 200);
        // Far right, the same on the other side.
        let rect = dock_rect_at(&layout((0, 200)), 800.0, 10_000);
        assert_eq!(rect.right - shadow_space(1.0), 1920 - margin - 200);
        // Without a widget, it still goes to the side margin.
        let rect = dock_rect_at(&layout((0, 0)), 800.0, -10_000);
        assert_eq!(rect.left + shadow_space(1.0), margin);
    }
}
