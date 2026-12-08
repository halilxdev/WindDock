//! Frosted glass behind the page of a dock or widget: Windows' own blur of what is behind the
//! window (`Compositor::CreateHostBackdropBrush`, open to Win32 windows with
//! `DWMWA_USE_HOSTBACKDROPBRUSH` since Windows 11), clipped to the rounded shape the page draws.
//! The tint, rim and grain stay in CSS, above it. Nothing is captured: Windows blurs.
//!
//! The page sends the rectangle of its glass, and again while it moves (`useGlass`). Everything
//! here runs on the main thread: the compositor needs its dispatcher queue, and the commands,
//! not async, run there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, WebviewWindow};
use windows::Foundation::TypedEventHandler;
use windows::System::{DispatcherQueue, DispatcherQueueController};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, Compositor, SpriteVisual};
use windows::UI::ViewManagement::UISettings;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
};
use windows::core::{BOOL, Interface};
use windows_numerics::{Vector2, Vector3};

/// The glass of a page: a rounded rectangle in physical pixels from the top left of its window,
/// and how visible it is (a dock fading in or out). Mirrored by `GlassPlate` in `src/types.ts`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct GlassPlate {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    opacity: f32,
}

impl GlassPlate {
    fn is_drawable(&self) -> bool {
        let numbers = [
            self.x,
            self.y,
            self.width,
            self.height,
            self.radius,
            self.opacity,
        ];
        numbers.iter().all(|value| value.is_finite()) && self.width >= 1.0 && self.height >= 1.0
    }
}

/// The compositor of the main thread, made at the first use.
struct Composing {
    compositor: Compositor,
    /// Keeps the dispatcher queue of the thread alive, when we made it.
    _queue: Option<DispatcherQueueController>,
}

/// The blur of one window.
struct Pane {
    hwnd: isize,
    _target: DesktopWindowTarget,
    visual: SpriteVisual,
    geometry: CompositionRoundedRectangleGeometry,
}

thread_local! {
    static COMPOSING: RefCell<Option<Composing>> = const { RefCell::new(None) };
    /// By window label.
    static PANES: RefCell<HashMap<String, Pane>> = RefCell::new(HashMap::new());
    /// Kept alive for its change event.
    static SETTINGS: RefCell<Option<UISettings>> = const { RefCell::new(None) };
}

/// Set when Windows refuses the attribute (before Windows 11): no use asking again.
static UNSUPPORTED: AtomicBool = AtomicBool::new(false);
static LOGGED: AtomicBool = AtomicBool::new(false);

fn compositor() -> Result<Compositor> {
    if let Some(compositor) =
        COMPOSING.with_borrow(|composing| composing.as_ref().map(|c| c.compositor.clone()))
    {
        return Ok(compositor);
    }
    let queue = match DispatcherQueue::GetForCurrentThread() {
        Ok(_) => None,
        // SAFETY: a fully initialised options struct with its own size; the queue belongs to
        // this thread, which runs the message loop of the app.
        Err(_) => Some(unsafe {
            CreateDispatcherQueueController(DispatcherQueueOptions {
                dwSize: size_of::<DispatcherQueueOptions>() as u32,
                threadType: DQTYPE_THREAD_CURRENT,
                apartmentType: DQTAT_COM_NONE,
            })
        }?),
    };
    let compositor = Compositor::new()?;
    COMPOSING.set(Some(Composing {
        compositor: compositor.clone(),
        _queue: queue,
    }));
    Ok(compositor)
}

/// A blur under the web view of the window `hwnd`.
fn create(hwnd: HWND) -> Result<Pane> {
    let on = BOOL(1);
    // SAFETY: a live window of this app; the attribute takes a BOOL of the given size.
    let allowed = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_HOSTBACKDROPBRUSH,
            (&raw const on).cast(),
            size_of::<BOOL>() as u32,
        )
    };
    if let Err(err) = allowed {
        UNSUPPORTED.store(true, Ordering::Relaxed);
        return Err(err.into());
    }
    let compositor = compositor()?;
    let interop: ICompositorDesktopInterop = compositor.cast()?;
    // SAFETY: a live window of this thread without another composition target of ours.
    // `false`: drawn behind its children, so under the web view.
    let target = unsafe { interop.CreateDesktopWindowTarget(hwnd, false) }?;
    let visual = compositor.CreateSpriteVisual()?;
    visual.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
    let geometry = compositor.CreateRoundedRectangleGeometry()?;
    visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&geometry)?)?;
    target.SetRoot(&visual)?;
    Ok(Pane {
        hwnd: hwnd.0 as isize,
        _target: target,
        visual,
        geometry,
    })
}

fn show(window: &WebviewWindow, plate: GlassPlate) -> Result<()> {
    let hwnd = window.hwnd()?;
    PANES.with_borrow_mut(|panes| {
        let label = window.label();
        // A window made again under the same label (a monitor plugged back) needs a new blur.
        if panes
            .get(label)
            .is_some_and(|pane| pane.hwnd != hwnd.0 as isize)
        {
            panes.remove(label);
        }
        if !panes.contains_key(label) {
            panes.insert(label.to_string(), create(hwnd)?);
        }
        let Some(pane) = panes.get(label) else {
            return Ok(());
        };
        let size = Vector2 {
            X: plate.width,
            Y: plate.height,
        };
        pane.visual.SetOffset(Vector3 {
            X: plate.x,
            Y: plate.y,
            Z: 0.0,
        })?;
        pane.visual.SetSize(size)?;
        pane.geometry.SetSize(size)?;
        pane.geometry.SetCornerRadius(Vector2 {
            X: plate.radius,
            Y: plate.radius,
        })?;
        pane.visual.SetOpacity(plate.opacity.clamp(0.0, 1.0))?;
        pane.visual.SetIsVisible(true)?;
        Ok(())
    })
}

fn hide(label: &str) {
    PANES.with_borrow(|panes| {
        if let Some(pane) = panes.get(label) {
            let _ = pane.visual.SetIsVisible(false);
        }
    });
}

/// The window `label` is gone.
pub fn forget(label: &str) {
    PANES.with_borrow_mut(|panes| {
        panes.remove(label);
    });
}

fn settings() -> Result<UISettings> {
    if let Some(settings) = SETTINGS.with_borrow(Clone::clone) {
        return Ok(settings);
    }
    let settings = UISettings::new()?;
    SETTINGS.set(Some(settings.clone()));
    Ok(settings)
}

/// Windows' "Transparency effects" (Settings > Personalisation > Colours). Off: no blur.
fn effects_enabled() -> bool {
    settings()
        .and_then(|settings| Ok(settings.AdvancedEffectsEnabled()?))
        .unwrap_or(true)
}

/// Tells the pages to ask for their glass again when "Transparency effects" is switched. Call
/// once, on the main thread.
pub fn watch(app: &AppHandle) {
    let handle = app.clone();
    let watched = settings().and_then(|settings| {
        settings.AdvancedEffectsEnabledChanged(&TypedEventHandler::new(move |_, _| {
            let _ = handle.emit("glass-changed", ());
            Ok(())
        }))?;
        Ok(())
    });
    if let Err(err) = watched {
        crate::log_error!("cannot watch the transparency setting: {err:#}");
    }
}

/// Puts the blur behind the page's glass, or removes it (`None`: the theme has none). Returns
/// whether it is on: the page then draws a lighter tint.
#[tauri::command]
pub fn set_glass(window: WebviewWindow, plate: Option<GlassPlate>) -> bool {
    let plate = plate
        .filter(GlassPlate::is_drawable)
        .filter(|_| !UNSUPPORTED.load(Ordering::Relaxed) && effects_enabled());
    let Some(plate) = plate else {
        hide(window.label());
        return false;
    };
    match show(&window, plate) {
        Ok(()) => true,
        Err(err) => {
            // Once: this is asked for again at every move.
            if !LOGGED.swap(true, Ordering::Relaxed) {
                crate::log_error!("no blur behind {}: {err:#}", window.label());
            }
            false
        }
    }
}
