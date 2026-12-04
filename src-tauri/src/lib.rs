mod appbar;
mod backdrop;

use anyhow::{Context, Result};
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use window_vibrancy::{apply_acrylic, apply_blur, apply_mica};
use windows::Win32::Foundation::RECT;

/// Bar height in logical pixels. Mirrors `--bar-height` in `src/styles/global.css`;
/// both will come from the theme at step 6.
const BAR_HEIGHT_LOGICAL: f64 = 48.0;

/// Tint (RGBA) for the blur/acrylic variants: the CSS glass layer provides most of the colour.
const ACRYLIC_TINT: (u8, u8, u8, u8) = (20, 20, 24, 90);

const PRIMARY_BAR_LABEL: &str = "bar-primary";

/// Windows backdrop effect. Default is Mica: on the dev machine (Windows 11 build 26300)
/// acrylic and blur-behind render a flat grey, Mica really shows the desktop.
/// TEMPORARY: `WINDDOCK_BACKDROP` (`none`, `blur`, `acrylic`, `mica`) overrides it for
/// diagnostics; replaced by the theme setting at step 6.
fn apply_backdrop(window: &tauri::WebviewWindow) -> Result<()> {
    let mode = std::env::var("WINDDOCK_BACKDROP").unwrap_or_else(|_| "swca4".into());
    match mode.as_str() {
        "none" => {}
        "blur" => apply_blur(window, Some(ACRYLIC_TINT)).context("blur failed")?,
        "swca3" => backdrop::set_accent(window.hwnd()?, backdrop::ACCENT_BLUR_BEHIND, ACRYLIC_TINT)?,
        "swca4" => backdrop::set_accent(
            window.hwnd()?,
            backdrop::ACCENT_ACRYLIC_BLUR_BEHIND,
            ACRYLIC_TINT,
        )?,
        "acrylic" => apply_acrylic(window, Some(ACRYLIC_TINT)).context("acrylic failed")?,
        _ => apply_mica(window, Some(true)).context("mica failed")?,
    }
    Ok(())
}

/// Creates the glass bar on the primary monitor and reserves its screen space.
fn create_primary_bar(app: &AppHandle) -> Result<()> {
    let monitor = app
        .primary_monitor()?
        .context("no primary monitor found")?;
    let pos = monitor.position();
    let size = monitor.size();
    let height = (BAR_HEIGHT_LOGICAL * monitor.scale_factor()).round() as i32;

    let window = WebviewWindowBuilder::new(app, PRIMARY_BAR_LABEL, WebviewUrl::default())
        .decorations(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()?;


    let monitor_rect = RECT {
        left: pos.x,
        top: pos.y,
        right: pos.x + size.width as i32,
        bottom: pos.y + size.height as i32,
    };
    let hwnd = window.hwnd()?;
    let placed = appbar::register_bottom(hwnd, monitor_rect, height)?;
    appbar::place_window(hwnd, placed)?;
    apply_backdrop(&window)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            create_primary_bar(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::ExitRequested { .. } = event
                && let Some(hwnd) = app
                    .get_webview_window(PRIMARY_BAR_LABEL)
                    .and_then(|w| w.hwnd().ok())
            {
                appbar::unregister(hwnd);
            }
        });
}
