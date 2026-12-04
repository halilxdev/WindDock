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

use crate::config::{BarElement, BarPosition, Config};
use crate::monitors::{self, MonitorInfo, Orientation};
use crate::{appbar, backdrop};

/// Bar height in logical pixels. Mirrors `--bar-height` in `src/styles/global.css`;
/// both will come from the theme at step 6.
const BAR_HEIGHT_LOGICAL: f64 = 48.0;

const LABEL_PREFIX: &str = "bar-";

/// What a bar's frontend needs to lay itself out. Mirrored by `BarContext` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct BarContext {
    pub monitor_id: String,
    pub orientation: Orientation,
    pub scale_factor: f64,
    pub position: BarPosition,
    pub elements: Vec<BarElement>,
}

/// Latest context and target rectangle (physical pixels) of every bar, by window label.
#[derive(Default)]
pub struct BarsState {
    contexts: Mutex<HashMap<String, BarContext>>,
    targets: Mutex<HashMap<String, RECT>>,
    /// Last config that parsed correctly, used while `config.json` is invalid.
    config: Mutex<Config>,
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
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()?)
}

/// Puts `window` on its monitor and updates the reserved space. Placed twice: moving a
/// window to a monitor with another DPI makes Windows resize it, the second pass fixes that.
fn dock(app: &AppHandle, window: &WebviewWindow, monitor: &MonitorInfo) -> Result<()> {
    let hwnd = window.hwnd()?;
    let height = (BAR_HEIGHT_LOGICAL * monitor.scale_factor).round() as i32;
    let rect = appbar::reserve_bottom(hwnd, monitor_rect(monitor), height);
    // The target is recorded first: `keep_in_place` compares against it while we move.
    if let Ok(mut targets) = app.state::<BarsState>().targets.lock() {
        targets.insert(window.label().to_string(), rect);
    }
    appbar::place_window(hwnd, rect)?;
    appbar::place_window(hwnd, rect)?;
    Ok(())
}

/// Brings the bar windows in line with the monitors that exist and the config:
/// removes bars of unplugged or disabled monitors, then creates missing bars and
/// re-places the others. Removal comes first: changing the AppBar set makes the shell
/// move the remaining bars, so they must be placed last.
pub fn reconcile(app: &AppHandle) -> Result<()> {
    let state = app.state::<BarsState>();
    let config = match Config::read(app) {
        Ok(config) => {
            if let Ok(mut last_valid) = state.config.lock() {
                *last_valid = config.clone();
            }
            config
        }
        Err(err) => {
            // Keep what worked: a typo while editing must not make the bars vanish.
            eprintln!("{err:#}: keeping the last valid configuration");
            state.config.lock().map(|c| c.clone()).unwrap_or_default()
        }
    };

    let mut wanted = Vec::new();
    for monitor in monitors::list(app)? {
        let settings = config.monitor(&monitor.id);
        if !settings.enabled {
            continue;
        }
        let context = BarContext {
            monitor_id: monitor.id.clone(),
            orientation: monitor.orientation,
            scale_factor: monitor.scale_factor,
            position: settings.position,
            elements: settings.elements_or_default(monitor.orientation),
        };
        wanted.push((format!("{LABEL_PREFIX}{}", monitor.id), monitor, context));
    }
    let wanted_labels: HashSet<&str> = wanted.iter().map(|(label, ..)| label.as_str()).collect();

    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX) && !wanted_labels.contains(label.as_str()) {
            if let Ok(mut targets) = state.targets.lock() {
                targets.remove(&label);
            }
            if let Ok(mut contexts) = state.contexts.lock() {
                contexts.remove(&label);
            }
            if let Ok(hwnd) = window.hwnd() {
                appbar::unregister(hwnd);
            }
            window.destroy()?;
        }
    }

    for (label, monitor, context) in &wanted {
        state
            .contexts
            .lock()
            .map_err(|_| anyhow::anyhow!("bars state poisoned"))?
            .insert(label.clone(), context.clone());

        match app.get_webview_window(label) {
            Some(window) => {
                dock(app, &window, monitor)?;
                // `emit_to`, not `emit`: a plain emit reaches every bar and the last one wins.
                window.emit_to(label.as_str(), "bar-context", context)?;
            }
            None => {
                let window = create_window(app, label)
                    .with_context(|| format!("cannot create {label}"))?;
                appbar::register(window.hwnd()?)?;
                dock(app, &window, monitor)?;
                backdrop::apply(&window)?;
            }
        }
    }
    Ok(())
}

/// Puts a bar back on its target rectangle if something else (the shell, a display
/// change) moved or resized it. Bounded, so a fight with the shell cannot spin.
pub fn keep_in_place(window: &tauri::Window) {
    static BURST: Mutex<Option<(Instant, u32)>> = Mutex::new(None);

    let Some(target) = window
        .state::<BarsState>()
        .targets
        .lock()
        .ok()
        .and_then(|targets| targets.get(window.label()).copied())
    else {
        return;
    };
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
        let _ = appbar::place_window(hwnd, target);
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

pub fn is_bar(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}
