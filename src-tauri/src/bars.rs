//! One bar window per enabled monitor: creation, placement, removal, and the context
//! (monitor facts + user config) sent to each bar's frontend.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::RECT;

use crate::config::{BarElement, BarPosition, Config, PinnedApp, WindowsScope};
use crate::monitors::{self, MonitorInfo, Orientation};
use crate::{appbar, theme};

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

const LABEL_PREFIX: &str = "bar-";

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
    /// Hidden dock: the page plays its enter and exit animation on `dock-visible` events.
    pub auto_hide: bool,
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
}

/// Where a bar is on screen, for placing popups next to it.
pub struct BarGeometry {
    /// The bar window rectangle, physical pixels.
    pub rect: RECT,
    pub scale: f64,
    /// The monitor rectangle, physical pixels.
    pub monitor: RECT,
    pub monitor_id: String,
}

pub fn geometry(app: &AppHandle, label: &str) -> Option<BarGeometry> {
    let state = app.state::<BarsState>();
    let rect = state.targets.lock().ok()?.get(label)?.rect;
    let layout = state.layouts.lock().ok()?.get(label)?.clone();
    Some(BarGeometry {
        rect,
        scale: layout.monitor.scale_factor,
        monitor: monitor_rect(&layout.monitor),
        monitor_id: layout.monitor.id,
    })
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
            layouts.iter().filter(|(_, layout)| layout.auto_hide).map(|(label, _)| label.clone()).collect()
        })
        .unwrap_or_default()
}

/// Whether the hidden dock `label` is on screen.
pub fn is_revealed(app: &AppHandle, label: &str) -> bool {
    app.state::<BarsState>().revealed.lock().map(|set| set.contains(label)).unwrap_or(false)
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
        });
    });
}

/// Hides a hidden dock again: the page plays its exit animation (unless `animate` is false),
/// then the window is hidden, unless the dock was revealed again meanwhile.
pub fn conceal(app: &AppHandle, label: &str, animate: bool) {
    set_revealed(app, label, false);
    let _ = app.emit_to(label, "dock-visible", false);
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
            if let Some(hwnd) = target.get_webview_window(&label).and_then(|window| window.hwnd().ok()) {
                appbar::hide_window(hwnd);
            }
        });
    });
}

/// Saves the pinned apps and their order for one monitor in `config.json`, and updates
/// that monitor's bar right away (the file watcher would only do it after its debounce).
#[tauri::command]
pub fn set_apps(
    app: AppHandle,
    monitor_id: String,
    pinned: Vec<PinnedApp>,
    app_order: Vec<String>,
    state: tauri::State<'_, BarsState>,
) -> Result<(), String> {
    let mut config = Config::read(&app).map_err(|err| format!("{err:#}"))?;
    let entry = config.monitors.entry(monitor_id.clone()).or_default();
    entry.pinned = pinned.clone();
    entry.app_order = app_order.clone();
    config.write(&app).map_err(|err| format!("{err:#}"))?;
    if let Ok(mut last_valid) = state.config.lock() {
        *last_valid = config;
    }

    let label = format!("{LABEL_PREFIX}{monitor_id}");
    let updated = state.contexts.lock().ok().and_then(|mut contexts| {
        let context = contexts.get_mut(&label)?;
        context.pinned = pinned;
        context.app_order = app_order;
        Some(context.clone())
    });
    if let Some(context) = updated {
        let _ = app.emit_to(label.as_str(), "bar-context", context);
    }
    Ok(())
}

/// Frontend asks for its own context at start-up (events only cover later changes).
#[tauri::command]
pub fn bar_context(window: WebviewWindow, state: tauri::State<'_, BarsState>) -> Option<BarContext> {
    state.contexts.lock().ok()?.get(window.label()).cloned()
}

fn monitor_rect(m: &MonitorInfo) -> RECT {
    RECT {
        left: m.x,
        top: m.y,
        right: m.x + m.width as i32,
        bottom: m.y + m.height as i32,
    }
}

fn create_window(app: &AppHandle, label: &str) -> Result<WebviewWindow> {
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
fn dock(app: &AppHandle, window: &WebviewWindow, monitor: &MonitorInfo, auto_hide: bool) -> Result<()> {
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
        .map(|mut set| if auto_hide { set.remove(&label) } else { !set.insert(label.clone()) })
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
        layouts.insert(label, Layout { monitor: monitor.clone(), strip, auto_hide });
    }
    apply_layout(app, window)
}

/// Computes the dock rectangle (centred, as wide as its content, inside the strip) and
/// moves the window there. Placed twice: moving a window to a monitor with another DPI
/// makes Windows resize it, the second pass fixes that.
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

    let scale = layout.monitor.scale_factor;
    let monitor_width = layout.monitor.width as i32;
    let max_width = monitor_width - (2.0 * BAR_SIDE_MARGIN_LOGICAL * scale).round() as i32;
    let width = ((logical_width * scale).round() as i32).clamp(1, max_width.max(1));
    let height = (bar_height_logical(layout.monitor.orientation) * scale).round() as i32;
    let left = layout.monitor.x + (monitor_width - width) / 2;
    let bottom = layout.strip.bottom - (BAR_MARGIN_BOTTOM_LOGICAL * scale).round() as i32;
    let placement = Placement {
        rect: RECT { left, top: bottom - height, right: left + width, bottom },
    };

    // The target is recorded first: `keep_in_place` compares against it while we move.
    if let Ok(mut targets) = state.targets.lock() {
        targets.insert(label, placement);
    }
    let hwnd = window.hwnd()?;
    let show = !layout.auto_hide || is_revealed(app, window.label());
    appbar::place_window(hwnd, placement, show)?;
    appbar::place_window(hwnd, placement, show)?;
    // A bar that became a hidden dock (the setting was just turned on) is still on screen:
    // it leaves with its exit animation.
    if !show && appbar::is_shown(hwnd) {
        conceal(app, window.label(), true);
    }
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
        eprintln!("cannot resize the bar: {err:#}");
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
            eprintln!("{err:#}: keeping the last valid configuration");
            crate::config_issues::report(app, "config", Some(format!("{err:#}")));
            state.config.lock().map(|c| c.clone()).unwrap_or_default()
        }
    };

    let mut wanted = Vec::new();
    let monitor_list = monitors::list(app)?;
    let primary_id = monitors::primary_id(&monitor_list).unwrap_or_default();
    for monitor in monitor_list {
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
            auto_hide: settings.auto_hide,
        };
        wanted.push((format!("{LABEL_PREFIX}{}", monitor.id), monitor, context, settings.auto_hide));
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

    for (label, monitor, context, auto_hide) in &wanted {
        state
            .contexts
            .lock()
            .map_err(|_| anyhow::anyhow!("bars state poisoned"))?
            .insert(label.clone(), context.clone());

        match app.get_webview_window(label) {
            Some(window) => {
                dock(app, &window, monitor, *auto_hide)?;
                // `emit_to`, not `emit`: a plain emit reaches every bar and the last one wins.
                window.emit_to(label.as_str(), "bar-context", context)?;
            }
            None => {
                let window = create_window(app, label)
                    .with_context(|| format!("cannot create {label}"))?;
                appbar::guard_frame(window.hwnd()?);
                appbar::make_non_activating(window.hwnd()?);
                dock(app, &window, monitor, *auto_hide)?;
            }
        }
    }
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
                eprintln!("cannot update the bars: {err:#}");
            }
        });
    });
}

/// Gives every reserved screen strip back to the desktop.
pub fn unregister_all(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX)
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
