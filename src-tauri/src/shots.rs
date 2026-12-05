//! Pictures of the open windows for the Start screen and the hover preview.
//!
//! The page shows them as plain images, so it can round their corners and fit them exactly in
//! their frame (a DWM thumbnail is always a square drawn above the page). A window is drawn
//! into a bitmap with `PrintWindow`, shrunk by GDI, and sent as a PNG data URL.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, HALFTONE, HGDIOBJ,
    ReleaseDC, SRCCOPY, SelectObject, SetBrushOrgEx, SetStretchBltMode, StretchBlt,
};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsHungAppWindow, IsIconic};

use crate::icons::{bitmap_bgra, encode_png};

/// `PW_RENDERFULLCONTENT`: also draws windows that use the GPU (browsers, Store apps).
const PW_RENDERFULLCONTENT: u32 = 2;

/// The picture of window `id`, at most `max_width` pixels wide (the real size if smaller), as a
/// `data:image/png` URL. `None` for a minimised or vanished window.
#[tauri::command]
pub async fn capture_window(id: i64, max_width: u32) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || capture(id, max_width.clamp(16, 1600) as i32))
        .await
        .ok()
        .flatten()
}

fn capture(id: i64, max_width: i32) -> Option<String> {
    let hwnd = HWND(id as usize as *mut _);
    // SAFETY: plain queries on a window handle; they fail cleanly if the window is gone.
    let (width, height) = unsafe {
        // PrintWindow waits for the window to draw itself: a hung program would block this
        // thread for good (one more each second the preview refreshes).
        if IsIconic(hwnd).as_bool() || IsHungAppWindow(hwnd).as_bool() {
            return None;
        }
        // The visible frame, without the invisible resize border Windows adds around it.
        let mut rect = RECT::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut rect).cast(),
            size_of::<RECT>() as u32,
        )
        .is_err()
        {
            GetWindowRect(hwnd, &mut rect).ok()?;
        }
        (rect.right - rect.left, rect.bottom - rect.top)
    };
    if width < 8 || height < 8 {
        return None;
    }
    let (out_width, out_height) = if width > max_width {
        let scaled = i64::from(height) * i64::from(max_width) / i64::from(width);
        (max_width, scaled.max(1) as i32)
    } else {
        (width, height)
    };
    let pixels = draw(hwnd, width, height, out_width, out_height)?;
    encode_png(out_width, out_height, pixels)
}

/// Draws the window into a full-size bitmap, shrinks it with GDI (smooth "halftone" scaling,
/// much faster than doing it pixel by pixel) and reads the result as opaque BGRA.
fn draw(hwnd: HWND, width: i32, height: i32, out_width: i32, out_height: i32) -> Option<Vec<u8>> {
    // SAFETY: every GDI object created here is released before returning; the window handle
    // is only read by `PrintWindow`, which fails cleanly if it is gone.
    unsafe {
        let screen = GetDC(None);
        let memory = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        let old = SelectObject(memory, HGDIOBJ(bitmap.0));
        let drawn = PrintWindow(hwnd, memory, PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT)).as_bool();
        let small_dc = CreateCompatibleDC(Some(screen));
        let small = CreateCompatibleBitmap(screen, out_width, out_height);
        let small_old = SelectObject(small_dc, HGDIOBJ(small.0));
        let scaled = drawn && {
            SetStretchBltMode(small_dc, HALFTONE);
            let _ = SetBrushOrgEx(small_dc, 0, 0, None);
            StretchBlt(
                small_dc,
                0,
                0,
                out_width,
                out_height,
                Some(memory),
                0,
                0,
                width,
                height,
                SRCCOPY,
            )
            .as_bool()
        };
        SelectObject(small_dc, small_old);
        SelectObject(memory, old);
        let pixels = if scaled {
            bitmap_bgra(small, out_width, out_height)
        } else {
            None
        };
        let _ = DeleteObject(HGDIOBJ(small.0));
        let _ = DeleteDC(small_dc);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
        let mut pixels = pixels?;
        for px in pixels.as_chunks_mut::<4>().0 {
            px[3] = 255; // GDI leaves alpha at 0
        }
        Some(pixels)
    }
}
