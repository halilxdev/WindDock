//! Frosted glass behind the page of a dock or widget: Windows' own blur of what is behind the
//! window (`Compositor::CreateHostBackdropBrush`, open to Win32 windows with
//! `DWMWA_USE_HOSTBACKDROPBRUSH` since Windows 11), its colours made richer if the theme asks,
//! clipped to the rounded shape the page draws, with a crisp edge or a soft one. The tint, rim
//! and grain stay in CSS, above it. Nothing is captured: the compositor does it all.
//!
//! The page sends the rectangle of its glass, and again while it moves (`useGlass`). Everything
//! here runs on the main thread: the compositor needs its dispatcher queue, and the commands,
//! not async, run there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, WebviewWindow};
use windows::Foundation::{IPropertyValue, PropertyValue, TypedEventHandler};
use windows::Graphics::Effects::{
    IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl,
};
use windows::System::{DispatcherQueue, DispatcherQueueController};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{
    CompositionBrush, CompositionEffectSourceParameter, CompositionRoundedRectangleGeometry,
    Compositor, ContainerVisual, SpriteVisual,
};
use windows::UI::ViewManagement::UISettings;
use windows::Win32::Foundation::{E_INVALIDARG, HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
};
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
};
use windows::core::{BOOL, GUID, HSTRING, Interface, PCWSTR};
use windows_core::implement;
use windows_numerics::{Vector2, Vector3};

use crate::window_tracker;

/// Steps of a soft edge: fine enough that none shows.
const FEATHER_STEPS: usize = 12;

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
    /// Colours behind: 1 as they are, more for richer ones.
    saturation: f32,
    /// Width of the soft edge, half inside the shape and half outside; 0: crisp.
    feather: f32,
    /// No blur while an app window is under the glass (a hidden dock coming out over it).
    desktop_only: bool,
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
            self.saturation,
            self.feather,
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

/// One rounded shape showing the blur.
struct Layer {
    visual: SpriteVisual,
    geometry: CompositionRoundedRectangleGeometry,
}

/// The blur of one window: one layer for a crisp edge, a pile of them for a soft one.
struct Pane {
    hwnd: isize,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    layers: Vec<Layer>,
    brush: CompositionBrush,
    /// What the brush was made with.
    saturation: f32,
}

// Never dropped: at process exit, the destructors of thread-local values run under the loader
// lock, where releasing composition objects can hang. The blur of a closed window is still freed.
thread_local! {
    static COMPOSING: RefCell<ManuallyDrop<Option<Composing>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
    /// By window label.
    static PANES: RefCell<ManuallyDrop<HashMap<String, Pane>>> =
        RefCell::new(ManuallyDrop::new(HashMap::new()));
    /// Kept alive for its change event.
    static SETTINGS: RefCell<ManuallyDrop<Option<UISettings>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
}

/// Set when Windows refuses the attribute (before Windows 11): no use asking again.
static UNSUPPORTED: AtomicBool = AtomicBool::new(false);
static LOGGED: AtomicBool = AtomicBool::new(false);

/// `CLSID_D2D1ColorMatrix`.
const COLOR_MATRIX: GUID = GUID::from_u128(0x921f03d6_641c_47df_852d_b4bb6153ae11);

/// Richer colours behind the glass, as Apple's does: a Direct2D colour matrix the compositor
/// runs on the blur. It describes itself through these interfaces.
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Saturate {
    amount: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffect_Impl for Saturate_Impl {
    fn Name(&self) -> windows::core::Result<HSTRING> {
        Ok(HSTRING::from("saturate"))
    }

    fn SetName(&self, _: &HSTRING) -> windows::core::Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectSource_Impl for Saturate_Impl {}

/// The 5x4 matrix of Direct2D (one row per input: red, green, blue, alpha, offset) that scales
/// the distance of each colour from its grey (Rec. 709 luminance) by `amount`.
fn saturation_matrix(amount: f32) -> [f32; 20] {
    let rest = 1.0 - amount;
    let (r, g, b) = (0.2126 * rest, 0.7152 * rest, 0.0722 * rest);
    [
        r + amount,
        r,
        r,
        0.0, //
        g,
        g + amount,
        g,
        0.0, //
        b,
        b,
        b + amount,
        0.0, //
        0.0,
        0.0,
        0.0,
        1.0, //
        0.0,
        0.0,
        0.0,
        0.0,
    ]
}

impl IGraphicsEffectD2D1Interop_Impl for Saturate_Impl {
    fn GetEffectId(&self) -> windows::core::Result<GUID> {
        Ok(COLOR_MATRIX)
    }

    fn GetNamedPropertyMapping(
        &self,
        _: &PCWSTR,
        _: *mut u32,
        _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> windows::core::Result<()> {
        // No property is animated.
        Err(E_INVALIDARG.into())
    }

    fn GetPropertyCount(&self) -> windows::core::Result<u32> {
        Ok(3)
    }

    fn GetProperty(&self, index: u32) -> windows::core::Result<IPropertyValue> {
        let value = match index {
            0 => PropertyValue::CreateSingleArray(&saturation_matrix(self.amount))?,
            // Premultiplied alpha, then clamped to valid colours.
            1 => PropertyValue::CreateUInt32(1)?,
            2 => PropertyValue::CreateBoolean(true)?,
            _ => return Err(E_INVALIDARG.into()),
        };
        value.cast()
    }

    fn GetSource(&self, index: u32) -> windows::core::Result<IGraphicsEffectSource> {
        match index {
            0 => Ok(self.source.clone()),
            _ => Err(E_INVALIDARG.into()),
        }
    }

    fn GetSourceCount(&self) -> windows::core::Result<u32> {
        Ok(1)
    }
}

/// What the glass shows: Windows' blur of what is behind, with `saturation` applied.
fn glass_brush(compositor: &Compositor, saturation: f32) -> Result<CompositionBrush> {
    let backdrop = compositor.CreateHostBackdropBrush()?;
    if (saturation - 1.0).abs() < 0.01 {
        return Ok(backdrop.cast()?);
    }
    let name = HSTRING::from("backdrop");
    let source: IGraphicsEffectSource = CompositionEffectSourceParameter::Create(&name)?.cast()?;
    let effect: IGraphicsEffect = Saturate {
        amount: saturation,
        source,
    }
    .into();
    let brush = compositor.CreateEffectFactory(&effect)?.CreateBrush()?;
    brush.SetSourceParameter(&name, &backdrop)?;
    Ok(brush.cast()?)
}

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
    COMPOSING.set(ManuallyDrop::new(Some(Composing {
        compositor: compositor.clone(),
        _queue: queue,
    })));
    Ok(compositor)
}

/// A blur under the web view of the window `hwnd`.
fn create(hwnd: HWND, saturation: f32) -> Result<Pane> {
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
    let root = compositor.CreateContainerVisual()?;
    target.SetRoot(&root)?;
    Ok(Pane {
        hwnd: hwnd.0 as isize,
        _target: target,
        root,
        layers: Vec::new(),
        brush: glass_brush(&compositor, saturation)?,
        saturation,
    })
}

/// Opacities of `count` stacked copies of the blur, outermost first, such that the pile hides the
/// sharp desktop by `opacity` x smoothstep(k / count) where `k` of them overlap: `opacity` in the
/// middle, fading to nothing at the edge. (A container's own opacity would multiply each copy.)
fn layer_opacities(opacity: f32, count: usize) -> Vec<f32> {
    let mut below = 0.0;
    (1..=count)
        .map(|step| {
            let t = step as f32 / count as f32;
            let covered = opacity * t * t * (3.0 - 2.0 * t);
            let alpha = if below < 1.0 {
                1.0 - (1.0 - covered) / (1.0 - below)
            } else {
                0.0
            };
            below = covered;
            alpha
        })
        .collect()
}

/// Where each of `count` layers sits, outermost first: how far it is inset from the shape
/// (negative: outside it), from half the feather outside to half of it inside.
fn layer_insets(feather: f32, count: usize) -> Vec<f32> {
    if count < 2 {
        return vec![0.0; count];
    }
    (0..count)
        .map(|index| feather * (index as f32 / (count - 1) as f32 - 0.5))
        .collect()
}

impl Pane {
    /// Makes the pile `count` layers high.
    fn set_layers(&mut self, compositor: &Compositor, count: usize) -> Result<()> {
        if self.layers.len() == count {
            return Ok(());
        }
        let children = self.root.Children()?;
        children.RemoveAll()?;
        self.layers.clear();
        for _ in 0..count {
            let visual = compositor.CreateSpriteVisual()?;
            visual.SetBrush(&self.brush)?;
            let geometry = compositor.CreateRoundedRectangleGeometry()?;
            visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&geometry)?)?;
            children.InsertAtTop(&visual)?;
            self.layers.push(Layer { visual, geometry });
        }
        Ok(())
    }

    /// Draws the layers in the shape of `plate`.
    fn shape(&self, plate: &GlassPlate) -> Result<()> {
        let count = self.layers.len();
        let feather = plate
            .feather
            .clamp(0.0, plate.width.min(plate.height) / 2.0);
        let opacities = layer_opacities(plate.opacity.clamp(0.0, 1.0), count);
        for ((layer, inset), opacity) in self
            .layers
            .iter()
            .zip(layer_insets(feather, count))
            .zip(opacities)
        {
            let size = Vector2 {
                X: (plate.width - 2.0 * inset).max(0.0),
                Y: (plate.height - 2.0 * inset).max(0.0),
            };
            let radius = (plate.radius - inset).max(0.0);
            layer.visual.SetOffset(Vector3 {
                X: plate.x + inset,
                Y: plate.y + inset,
                Z: 0.0,
            })?;
            layer.visual.SetSize(size)?;
            layer.geometry.SetSize(size)?;
            layer.geometry.SetCornerRadius(Vector2 {
                X: radius,
                Y: radius,
            })?;
            layer.visual.SetOpacity(opacity)?;
        }
        Ok(())
    }
}

fn show(window: &WebviewWindow, plate: GlassPlate) -> Result<()> {
    let hwnd = window.hwnd()?;
    let saturation = plate.saturation.clamp(0.0, 4.0);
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
            panes.insert(label.to_string(), create(hwnd, saturation)?);
        }
        let Some(pane) = panes.get_mut(label) else {
            return Ok(());
        };
        // The theme changed the colours behind: a new brush.
        if (pane.saturation - saturation).abs() >= 0.01 {
            pane.brush = glass_brush(&compositor()?, saturation)?;
            for layer in &pane.layers {
                layer.visual.SetBrush(&pane.brush)?;
            }
            pane.saturation = saturation;
        }
        let steps = if plate.feather >= 1.0 {
            FEATHER_STEPS
        } else {
            1
        };
        pane.set_layers(&compositor()?, steps)?;
        pane.shape(&plate)?;
        pane.root.SetIsVisible(true)?;
        Ok(())
    })
}

/// Whether an app window is under the glass of `window` right now.
fn over_a_window(window: &WebviewWindow, plate: &GlassPlate) -> bool {
    let Ok(origin) = window.outer_position() else {
        return false;
    };
    let (left, top) = (origin.x + plate.x as i32, origin.y + plate.y as i32);
    window_tracker::any_window_over(RECT {
        left,
        top,
        right: left + plate.width as i32,
        bottom: top + plate.height as i32,
    })
}

fn hide(label: &str) {
    PANES.with_borrow(|panes| {
        if let Some(pane) = panes.get(label) {
            let _ = pane.root.SetIsVisible(false);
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
    if let Some(settings) = SETTINGS.with_borrow(|settings| settings.as_ref().cloned()) {
        return Ok(settings);
    }
    let settings = UISettings::new()?;
    SETTINGS.set(ManuallyDrop::new(Some(settings.clone())));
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

/// Puts the blur behind the page's glass, or removes it (`None`: the theme has none, and
/// `desktop_only` over an app window). Returns whether it is on: the page then draws a lighter
/// tint.
#[tauri::command]
pub fn set_glass(window: WebviewWindow, plate: Option<GlassPlate>) -> bool {
    let plate = plate
        .filter(GlassPlate::is_drawable)
        .filter(|_| !UNSUPPORTED.load(Ordering::Relaxed) && effects_enabled())
        .filter(|plate| !plate.desktop_only || !over_a_window(&window, plate));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `[red, green, blue]` through the matrix.
    fn apply(matrix: [f32; 20], input: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|out| {
            (0..3)
                .map(|row| input[row] * matrix[row * 4 + out])
                .sum::<f32>()
                + matrix[16 + out]
        })
    }

    #[test]
    fn saturation_keeps_greys_and_pushes_colours_apart() {
        let grey = apply(saturation_matrix(1.8), [0.5, 0.5, 0.5]);
        assert!(grey.iter().all(|v| (v - 0.5).abs() < 1e-5));
        // Measured behind the glass: (180,110,110) comes out as about (224,98,98).
        let red = apply(saturation_matrix(1.8), [180.0, 110.0, 110.0]);
        assert!((red[0] - 224.0).abs() < 1.5 && (red[1] - 98.0).abs() < 1.5);
        // 1 changes nothing.
        let same = apply(saturation_matrix(1.0), [0.1, 0.6, 0.9]);
        assert!((same[0] - 0.1).abs() < 1e-5 && (same[2] - 0.9).abs() < 1e-5);
    }

    #[test]
    fn a_pile_of_layers_fades_from_the_middle_to_nothing() {
        // One layer: the opacity asked for.
        assert_eq!(layer_opacities(0.7, 1), vec![0.7]);
        assert_eq!(layer_insets(16.0, 1), vec![0.0]);
        for opacity in [0.0, 0.3, 0.72, 1.0] {
            let alphas = layer_opacities(opacity, FEATHER_STEPS);
            assert!(alphas.iter().all(|alpha| (0.0..=1.0).contains(alpha)));
            // Where all of them overlap, they hide the desktop by `opacity`.
            let shows = alphas
                .iter()
                .fold(1.0, |shows, alpha| shows * (1.0 - alpha));
            assert!((1.0 - shows - opacity).abs() < 1e-4, "{opacity}");
            // The outer edge is barely there.
            assert!(alphas[0] <= 0.03 * opacity + 1e-6);
        }
        let insets = layer_insets(16.0, FEATHER_STEPS);
        assert_eq!(insets.first(), Some(&-8.0));
        assert_eq!(insets.last(), Some(&8.0));
        assert!(insets.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    #[ignore = "creates an off-screen window and a compositor on this desktop"]
    fn the_blur_is_set_up_on_a_window() {
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_POPUP,
        };

        // SAFETY: a window of the predefined STATIC class, destroyed below.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                windows::core::w!("STATIC"),
                windows::core::w!("WindDock glass test"),
                WS_POPUP,
                -32000,
                -32000,
                200,
                80,
                None,
                None,
                None,
                None,
            )
        }
        .expect("test window");
        // The real setup, richer colours and soft edge included: any refusal of Windows shows
        // here.
        let mut pane = create(window, 1.8).expect("blur");
        let compositor = compositor().expect("compositor");
        pane.set_layers(&compositor, FEATHER_STEPS).expect("layers");
        pane.shape(&GlassPlate {
            x: 8.0,
            y: 8.0,
            width: 160.0,
            height: 60.0,
            radius: 20.0,
            opacity: 0.7,
            saturation: 1.8,
            feather: 16.0,
            desktop_only: false,
        })
        .expect("shape");
        pane.set_layers(&compositor, 1).expect("one layer");
        pane.brush = glass_brush(&compositor, 1.0).expect("plain brush");
        drop(pane);
        // SAFETY: the window made above.
        unsafe { DestroyWindow(window) }.expect("destroy");
    }
}
