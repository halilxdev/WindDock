//! Live previews of the open windows on the Start screen: DWM thumbnails, drawn by Windows
//! itself over the popup window, in the boxes the page reserves for them.
//!
//! The page sends where each box is (CSS pixels from the top-left of the popup); a thumbnail
//! is registered once per window, moved when the boxes move, and dropped when the window is
//! no longer shown or the popup closes. Thumbnails only draw, they never take the mouse: the
//! clicks reach the page underneath.

use std::sync::Mutex;

use serde::Deserialize;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION,
    DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE, DwmQueryThumbnailSourceSize,
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};

/// One box of the page. Mirrored by `PreviewSlot` in `src/types.ts`.
#[derive(Debug, Deserialize)]
pub struct PreviewSlot {
    /// The window (its handle, as listed by `list_windows`).
    pub id: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Registered thumbnails: window id and thumbnail handle.
static THUMBNAILS: Mutex<Vec<(i64, isize)>> = Mutex::new(Vec::new());

/// Shows a preview of each listed window in its box, and drops the others.
#[tauri::command]
pub fn set_previews(app: AppHandle, slots: Vec<PreviewSlot>) -> Result<(), String> {
    let popup = app
        .get_webview_window("popup")
        .ok_or("the popup window does not exist")?;
    let destination = popup.hwnd().map_err(|err| err.to_string())?;
    let scale = popup.scale_factor().unwrap_or(1.0);
    let mut thumbnails = THUMBNAILS
        .lock()
        .map_err(|_| "previews poisoned".to_string())?;

    thumbnails.retain(|(id, thumbnail)| {
        let keep = slots.iter().any(|slot| slot.id == *id);
        if !keep {
            // SAFETY: a handle we registered and have not released yet.
            unsafe {
                let _ = DwmUnregisterThumbnail(*thumbnail);
            }
        }
        keep
    });

    for slot in &slots {
        let known = thumbnails
            .iter()
            .find(|(id, _)| *id == slot.id)
            .map(|(_, thumbnail)| *thumbnail);
        let thumbnail = match known {
            Some(thumbnail) => thumbnail,
            None => {
                let source = HWND(slot.id as usize as *mut _);
                // SAFETY: both handles are windows; DWM checks them and fails cleanly if the
                // source window is gone.
                match unsafe { DwmRegisterThumbnail(destination, source) } {
                    Ok(thumbnail) => {
                        thumbnails.push((slot.id, thumbnail));
                        thumbnail
                    }
                    Err(_) => continue,
                }
            }
        };
        // Fit the window in its box, keeping its proportions, centred.
        // SAFETY: a thumbnail handle we registered.
        let size = unsafe { DwmQueryThumbnailSourceSize(thumbnail) }.unwrap_or_default();
        let (box_width, box_height) = (slot.width * scale, slot.height * scale);
        let (source_width, source_height) = (f64::from(size.cx.max(1)), f64::from(size.cy.max(1)));
        let fit = (box_width / source_width).min(box_height / source_height);
        let (width, height) = (source_width * fit, source_height * fit);
        let left = slot.x * scale + (box_width - width) / 2.0;
        let top = slot.y * scale + (box_height - height) / 2.0;
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_VISIBLE
                | DWM_TNP_OPACITY
                | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: RECT {
                left: left.round() as i32,
                top: top.round() as i32,
                right: (left + width).round() as i32,
                bottom: (top + height).round() as i32,
            },
            opacity: 255,
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        // SAFETY: a thumbnail handle we registered; `properties` lives for the call.
        unsafe {
            let _ = DwmUpdateThumbnailProperties(thumbnail, &properties);
        }
    }
    Ok(())
}

/// Drops every preview (the popup closes or shows something else).
pub fn clear() {
    if let Ok(mut thumbnails) = THUMBNAILS.lock() {
        for (_, thumbnail) in thumbnails.drain(..) {
            // SAFETY: a handle we registered and have not released yet.
            unsafe {
                let _ = DwmUnregisterThumbnail(thumbnail);
            }
        }
    }
}

#[tauri::command]
pub fn clear_previews() {
    clear();
}
