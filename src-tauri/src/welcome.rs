//! The welcome window: shown once, on the first start, and again from the settings.

use anyhow::Result;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::config::Config;

pub const LABEL: &str = "welcome";

/// Logical size: fits above the dock on a small screen (1280 x 720 and up).
const SIZE: (f64, f64) = (760.0, 580.0);

/// On the first start only. Remembered as soon as it opens, so that closing it is enough; the
/// settings can show it again.
pub fn show_first_time(app: &AppHandle) {
    let show = || -> Result<()> {
        let mut config = Config::read(app)?;
        if config.welcome_shown {
            return Ok(());
        }
        open(app)?;
        config.welcome_shown = true;
        config.write(app)
    };
    if let Err(err) = show() {
        crate::log_error!("welcome window: {err:#}");
    }
}

fn open(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.set_focus()?;
        return Ok(());
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("WindDock")
        .inner_size(SIZE.0, SIZE.1)
        .resizable(false)
        .maximizable(false)
        .center()
        .theme(Some(crate::theme::title_bar(app)))
        .build()?;
    Ok(())
}

/// Async: creating a window from a synchronous command deadlocks the webview on Windows.
#[tauri::command]
pub async fn open_welcome(app: AppHandle) -> Result<(), String> {
    open(&app).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
pub fn close_welcome(window: WebviewWindow) -> Result<(), String> {
    if window.label() != LABEL {
        return Ok(());
    }
    window.close().map_err(|err| err.to_string())
}
