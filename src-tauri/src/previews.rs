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
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_RECTSOURCE,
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
    /// Zoom into the window (1 or missing = the whole window, cropped to the box).
    #[serde(default)]
    pub zoom: Option<f64>,
}

/// The thumbnail is drawn this many device pixels beyond its box on every side, under the glass
/// frame: the page and Windows round positions differently, and without it a 1-2 px gap of
/// glass shows between the thumbnail and the frame.
const BLEED_PX: f64 = 2.0;

/// The popup window (the Start screen).
pub const POPUP: &str = "popup";

/// Registered thumbnails: the window they are drawn in (its label), the previewed window id
/// and the thumbnail handle.
static THUMBNAILS: Mutex<Vec<(String, i64, isize)>> = Mutex::new(Vec::new());

/// Shows a preview of each listed window in its box of `target` (the popup by default), and
/// drops the others of that target.
#[tauri::command]
pub fn set_previews(
    app: AppHandle,
    slots: Vec<PreviewSlot>,
    target: Option<String>,
) -> Result<(), String> {
    let target = target.unwrap_or_else(|| POPUP.to_string());
    let popup = app
        .get_webview_window(&target)
        .ok_or("the window to draw in does not exist")?;
    let destination = popup.hwnd().map_err(|err| err.to_string())?;
    let scale = popup.scale_factor().unwrap_or(1.0);
    let mut thumbnails = THUMBNAILS
        .lock()
        .map_err(|_| "previews poisoned".to_string())?;

    thumbnails.retain(|(label, id, thumbnail)| {
        if *label != target {
            return true;
        }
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
            .find(|(label, id, _)| *label == target && *id == slot.id)
            .map(|(_, _, thumbnail)| *thumbnail);
        let thumbnail = match known {
            Some(thumbnail) => thumbnail,
            None => {
                let source = HWND(slot.id as usize as *mut _);
                // SAFETY: both handles are windows; DWM checks them and fails cleanly if the
                // source window is gone.
                match unsafe { DwmRegisterThumbnail(destination, source) } {
                    Ok(thumbnail) => {
                        thumbnails.push((target.clone(), slot.id, thumbnail));
                        thumbnail
                    }
                    Err(_) => continue,
                }
            }
        };
        // Fill the box ("cover"): the window is cropped to the box's proportions, centred
        // sideways and kept from the top (the title bar and the start of the content matter
        // more than the bottom), so there is no empty band around it.
        // SAFETY: a thumbnail handle we registered.
        let size = unsafe { DwmQueryThumbnailSourceSize(thumbnail) }.unwrap_or_default();
        let (box_width, box_height) = (
            slot.width * scale + 2.0 * BLEED_PX,
            slot.height * scale + 2.0 * BLEED_PX,
        );
        let source = cover_source(
            f64::from(size.cx.max(1)),
            f64::from(size.cy.max(1)),
            box_width,
            box_height,
            slot.zoom.unwrap_or(1.0),
        );
        let left = slot.x * scale - BLEED_PX;
        let top = slot.y * scale - BLEED_PX;
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_RECTSOURCE
                | DWM_TNP_VISIBLE
                | DWM_TNP_OPACITY
                | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: RECT {
                left: left.round() as i32,
                top: top.round() as i32,
                right: (left + box_width).round() as i32,
                bottom: (top + box_height).round() as i32,
            },
            rcSource: source,
            opacity: 255,
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
        };
        // SAFETY: a thumbnail handle we registered; `properties` lives for the call.
        unsafe {
            let _ = DwmUpdateThumbnailProperties(thumbnail, &properties);
        }
    }
    Ok(())
}

/// The part of a `source_width` x `source_height` window that fills a box of the given size
/// without distortion: the full height when the window is wider than the box (cropped equally
/// left and right), the full width when it is taller (cropped at the bottom). `zoom` (1 or
/// more) then crops further, keeping the middle sideways and the top: a slight zoom hides the
/// window's margins and makes its content bigger.
fn cover_source(
    source_width: f64,
    source_height: f64,
    box_width: f64,
    box_height: f64,
    zoom: f64,
) -> RECT {
    let zoom = if zoom.is_finite() { zoom.max(1.0) } else { 1.0 };
    let box_ratio = box_width / box_height.max(1.0);
    let (width, height) = if source_width / source_height > box_ratio {
        (source_height * box_ratio, source_height)
    } else {
        (source_width, source_width / box_ratio)
    };
    let (width, height) = (width / zoom, height / zoom);
    let left = (source_width - width) / 2.0;
    RECT {
        left: left.round() as i32,
        top: 0,
        right: (left + width).round() as i32,
        bottom: height.round() as i32,
    }
}

/// Drops the previews drawn in `target` (it closes or shows something else).
pub fn clear_for(target: &str) {
    if let Ok(mut thumbnails) = THUMBNAILS.lock() {
        thumbnails.retain(|(label, _, thumbnail)| {
            if label != target {
                return true;
            }
            // SAFETY: a handle we registered and have not released yet.
            unsafe {
                let _ = DwmUnregisterThumbnail(*thumbnail);
            }
            false
        });
    }
}

/// Drops the previews of `target` (the popup by default).
#[tauri::command]
pub fn clear_previews(target: Option<String>) {
    clear_for(target.as_deref().unwrap_or(POPUP));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_window_is_cropped_on_both_sides() {
        // 2000x1000 in a square box: the middle 1000x1000.
        let rect = cover_source(2000.0, 1000.0, 100.0, 100.0, 1.0);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (500, 0, 1500, 1000)
        );
    }

    #[test]
    fn a_tall_window_keeps_its_top() {
        // 1000x2000 in a square box: the top 1000x1000.
        let rect = cover_source(1000.0, 2000.0, 100.0, 100.0, 1.0);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (0, 0, 1000, 1000)
        );
    }

    #[test]
    fn the_same_proportions_keep_everything() {
        let rect = cover_source(1600.0, 1000.0, 160.0, 100.0, 1.0);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (0, 0, 1600, 1000)
        );
    }

    #[test]
    fn a_zoom_keeps_the_middle_and_the_top() {
        // 2000x1000 in a square box, zoom 2: the middle 500x500 of the top.
        let rect = cover_source(2000.0, 1000.0, 100.0, 100.0, 2.0);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (750, 0, 1250, 500)
        );
        // Below 1 or not a number: no zoom.
        let rect = cover_source(1000.0, 1000.0, 100.0, 100.0, f64::NAN);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (0, 0, 1000, 1000)
        );
    }
}
