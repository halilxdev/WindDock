//! The wallpaper of each monitor, for the looks that take their colours from it (the
//! "Chameleon" theme). Read through the documented `IDesktopWallpaper`. The picture stays in
//! the app, and its path never leaves the backend. Choosing a wallpaper is in
//! `wallpaper_gallery.rs`, with the helpers of this module.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result, anyhow};
use serde::Serialize;
use tauri::WebviewWindow;
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::core::{PCWSTR, PWSTR};

use crate::media::data_url;

/// A picture larger than this is not read: the colour of the desktop stands in.
const MAX_BYTES: u64 = 30 * 1024 * 1024;

/// Mirrored by `Wallpaper` in `src/types.ts`.
#[derive(Debug, Serialize)]
pub struct Wallpaper {
    /// Changes when the desktop does, so that the page reads the picture only then.
    pub key: String,
    /// The picture as a data URL; None when the page already has it, or without a picture.
    pub image: Option<String>,
    /// The colour of the desktop, `#rrggbb`: shown alone, or around a picture.
    pub color: String,
}

/// What Windows shows on one monitor.
struct Desktop {
    /// Path of the picture, None for a plain colour.
    picture: Option<String>,
    color: String,
}

/// Copies a string allocated by COM for us, then frees it.
fn owned(text: PWSTR) -> Option<String> {
    // SAFETY: a NUL-terminated string from COM, read once before it is freed.
    unsafe {
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        copy
    }
}

/// NUL-terminated UTF-16.
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Runs `work` with the desktop wallpaper object, on a thread of its own in the apartment the
/// shell objects expect.
pub(crate) fn with_wallpaper<T: Send + 'static>(
    work: impl FnOnce(&IDesktopWallpaper) -> Result<T> + Send + 'static,
) -> Result<T> {
    std::thread::spawn(move || {
        // SAFETY: balanced by `CoUninitialize` below, on the same fresh thread, after the
        // interface has been dropped.
        let started = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        started.ok()?;
        // SAFETY: creates the documented shell object on this initialised thread; it is
        // released when dropped, before COM is uninitialised.
        let result = unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
            .map_err(anyhow::Error::from)
            .and_then(|wallpaper: IDesktopWallpaper| work(&wallpaper));
        // SAFETY: COM was initialised by this thread just above.
        unsafe { CoUninitialize() };
        result
    })
    .join()
    .map_err(|_| anyhow!("the wallpaper thread stopped"))?
}

/// The monitors Windows shows now: its own name (device path) for each, with its rectangle.
/// Unplugged monitors it still remembers are left out: they come with an empty rectangle.
pub(crate) fn attached(wallpaper: &IDesktopWallpaper) -> Result<Vec<(String, RECT)>> {
    let mut found = Vec::new();
    // SAFETY: documented calls on a live interface; every returned string is freed (`owned`),
    // and the device path passed back is NUL-terminated and outlives the call.
    unsafe {
        for index in 0..wallpaper.GetMonitorDevicePathCount()? {
            let Some(device) = wallpaper.GetMonitorDevicePathAt(index).ok().and_then(owned) else {
                continue;
            };
            let name = wide(&device);
            if let Ok(rect) = wallpaper.GetMonitorRECT(PCWSTR(name.as_ptr()))
                && rect.right > rect.left
                && rect.bottom > rect.top
            {
                found.push((device, rect));
            }
        }
    }
    Ok(found)
}

/// Windows' own name of the monitor whose top-left corner is at (`x`, `y`), physical pixels.
pub(crate) fn device_at(wallpaper: &IDesktopWallpaper, x: i32, y: i32) -> Result<Option<String>> {
    Ok(attached(wallpaper)?
        .into_iter()
        .find(|(_, rect)| rect.left == x && rect.top == y)
        .map(|(device, _)| device))
}

/// Path of the picture a monitor shows; None for a plain colour.
pub(crate) fn picture_of(wallpaper: &IDesktopWallpaper, device: &str) -> Result<Option<String>> {
    let name = wide(device);
    // SAFETY: the device path is NUL-terminated and outlives the call; `owned` frees the answer.
    let answer = unsafe { wallpaper.GetWallpaper(PCWSTR(name.as_ptr())) }?;
    let path = owned(answer).context("the wallpaper's path cannot be read")?;
    Ok((!path.is_empty()).then_some(path))
}

/// `COLORREF` is 0x00BBGGRR.
fn hex(colorref: u32) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        colorref & 0xff,
        (colorref >> 8) & 0xff,
        (colorref >> 16) & 0xff
    )
}

/// What Windows shows on the monitor whose top-left corner is at (`x`, `y`).
fn desktop(x: i32, y: i32) -> Result<Desktop> {
    with_wallpaper(move |wallpaper| {
        // SAFETY: a plain read on a live interface.
        let color = hex(unsafe { wallpaper.GetBackgroundColor()? }.0);
        // A monitor Windows does not list, or says nothing about: its colour at least.
        let picture = device_at(wallpaper, x, y)?
            .and_then(|device| picture_of(wallpaper, &device).ok().flatten());
        Ok(Desktop { picture, color })
    })
}

/// Changes when the picture or the colour does, without giving the path away.
fn key(picture: Option<&str>, color: &str) -> String {
    let mut hasher = DefaultHasher::new();
    color.hash(&mut hasher);
    if let Some(path) = picture {
        path.hash(&mut hasher);
        if let Ok(file) = std::fs::metadata(path) {
            file.len().hash(&mut hasher);
            file.modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .hash(&mut hasher);
        }
    }
    format!("{:016x}", hasher.finish())
}

fn picture(path: &str) -> Option<String> {
    let size = std::fs::metadata(path).ok()?.len();
    if size > MAX_BYTES {
        return None;
    }
    std::fs::read(path).ok().map(|bytes| data_url(&bytes))
}

fn read(x: i32, y: i32, known: Option<String>) -> Result<Wallpaper> {
    let desktop = desktop(x, y)?;
    let key = key(desktop.picture.as_deref(), &desktop.color);
    let image = if known.as_ref() == Some(&key) {
        None
    } else {
        desktop.picture.as_deref().and_then(picture)
    };
    Ok(Wallpaper {
        key,
        image,
        color: desktop.color,
    })
}

/// The wallpaper behind the window that asks (a dock or the widgets).
#[tauri::command]
pub async fn wallpaper(window: WebviewWindow, known: Option<String>) -> Option<Wallpaper> {
    let monitor = window.current_monitor().ok().flatten()?;
    let (x, y) = (monitor.position().x, monitor.position().y);
    tauri::async_runtime::spawn_blocking(move || read(x, y, known))
        .await
        .ok()?
        .inspect_err(|err| crate::log_error!("cannot read the wallpaper: {err:#}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colorref_is_blue_green_red() {
        assert_eq!(hex(0x00_33_66_99), "#996633");
    }

    #[test]
    fn the_key_follows_the_desktop() {
        assert_eq!(key(None, "#000000"), key(None, "#000000"));
        assert_ne!(key(None, "#000000"), key(None, "#ffffff"));
        assert_ne!(key(Some("a.jpg"), "#000000"), key(None, "#000000"));
    }

    /// Asks Windows about the real desktop (nothing is changed, nothing about it is printed):
    /// run by hand with `cargo test wallpaper -- --ignored`.
    #[test]
    #[ignore]
    fn windows_answers_for_the_main_monitor() {
        let found = read(0, 0, None).expect("the desktop of the main monitor");
        assert!(found.color.starts_with('#') && found.key.len() == 16);
        println!("a picture: {}", found.image.is_some());
        let again = read(0, 0, Some(found.key.clone())).expect("a second reading");
        assert_eq!(again.key, found.key);
        assert!(again.image.is_none());
    }
}
