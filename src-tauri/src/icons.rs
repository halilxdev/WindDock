//! Window and application icons: HICON -> PNG -> data URL, cached by key.
//!
//! Store apps all run inside ApplicationFrameHost.exe, so their icon is found through
//! their AppUserModelID rather than through the process.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HWND, LPARAM, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, HGDIOBJ, ReleaseDC,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    SHGetFileInfoW, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GCLP_HICON, GetClassLongPtrW, GetIconInfo, HICON, ICONINFO, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, WM_GETICON,
};
use windows::core::PCWSTR;

/// Icon size requested from the shell, in pixels (shown at ~28 px, crisp on high DPI).
const ICON_PX: i32 = 64;

/// `WM_GETICON` size parameter for the large icon.
const ICON_BIG: usize = 1;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(BASE64[(n >> 18) as usize & 63] as char);
        out.push(BASE64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Reads a bitmap as top-down 32-bit BGRA pixels.
pub(crate) fn bitmap_bgra(bitmap: HBITMAP, width: i32, height: i32) -> Option<Vec<u8>> {
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // negative = top-down rows
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    // SAFETY: `pixels` holds exactly width*height*4 bytes, matching the requested 32-bit
    // top-down format; `info` is initialised; the screen DC is released right after.
    let copied = unsafe {
        let hdc = GetDC(None);
        let lines = GetDIBits(
            hdc,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast::<c_void>()),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, hdc);
        lines
    };
    (copied != 0).then_some(pixels)
}

/// Encodes top-down BGRA pixels as a `data:image/png;base64,...` URL.
pub(crate) fn encode_png(width: i32, height: i32, mut bgra: Vec<u8>) -> Option<String> {
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2); // BGRA -> RGBA
    }
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        // Fast: these pictures are made often (window previews) and only travel in memory.
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&bgra).ok()?;
    }
    Some(format!("data:image/png;base64,{}", base64(&png_bytes)))
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Icon of a shell item (an exe path, or `shell:AppsFolder\<AppUserModelID>` for Store
/// apps) at a high resolution, through IShellItemImageFactory.
fn shell_item_icon(name: &str) -> Option<String> {
    let wide = to_wide(name);
    // SAFETY: `wide` is NUL-terminated and outlives the call. COM is initialised on the
    // UI thread, and `CoInitializeEx` is harmless when it already is.
    let factory: IShellItemImageFactory = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
    }
    .ok()?;
    // SAFETY: GetImage returns a bitmap we own; it is released below.
    let bitmap = unsafe {
        factory.GetImage(
            SIZE {
                cx: ICON_PX,
                cy: ICON_PX,
            },
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
        )
    }
    .ok()?;

    let result = (|| {
        let mut bmp = BITMAP::default();
        // SAFETY: `bmp` is a writable BITMAP of the size we pass; `bitmap` is a bitmap.
        let got = unsafe {
            GetObjectW(
                HGDIOBJ(bitmap.0),
                size_of::<BITMAP>() as i32,
                Some((&mut bmp as *mut BITMAP).cast::<c_void>()),
            )
        };
        if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
            return None;
        }
        let mut bgra = bitmap_bgra(bitmap, bmp.bmWidth, bmp.bmHeight)?;
        // A bitmap without any alpha is fully opaque, not fully transparent.
        if bgra.as_chunks::<4>().0.iter().all(|px| px[3] == 0) {
            for px in bgra.as_chunks_mut::<4>().0 {
                px[3] = 255;
            }
        }
        encode_png(bmp.bmWidth, bmp.bmHeight, bgra)
    })();

    // SAFETY: the bitmap came from GetImage, we own it and free it once.
    unsafe {
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
    }
    result
}

/// Converts an icon to a `data:image/png;base64,...` URL. Does not destroy `icon`.
fn icon_to_data_url(icon: HICON) -> Option<String> {
    let mut info = ICONINFO::default();
    // SAFETY: `icon` is a valid icon handle and `info` a writable ICONINFO.
    unsafe { GetIconInfo(icon, &mut info) }.ok()?;

    let result = (|| {
        let mut bmp = BITMAP::default();
        // SAFETY: `bmp` is a writable BITMAP of the size we pass; `hbmColor` is a bitmap.
        let got = unsafe {
            GetObjectW(
                HGDIOBJ(info.hbmColor.0),
                size_of::<BITMAP>() as i32,
                Some((&mut bmp as *mut BITMAP).cast::<c_void>()),
            )
        };
        if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
            return None;
        }
        let (width, height) = (bmp.bmWidth, bmp.bmHeight);
        let mut bgra = bitmap_bgra(info.hbmColor, width, height)?;

        // Old icons carry no alpha channel: the 1-bit mask says what is transparent.
        if bgra.as_chunks::<4>().0.iter().all(|px| px[3] == 0) {
            let mask = bitmap_bgra(info.hbmMask, width, height)?;
            for (px, m) in bgra
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(mask.as_chunks::<4>().0)
            {
                px[3] = if m[0] == 0 { 255 } else { 0 };
            }
        }
        encode_png(width, height, bgra)
    })();

    // SAFETY: the two bitmaps were created by GetIconInfo for us and are freed once.
    unsafe {
        let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
    }
    result
}

fn exe_icon(path: &str) -> Option<String> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHFILEINFOW::default();
    // SAFETY: `wide` is NUL-terminated and outlives the call; `info` is writable with the
    // size we pass.
    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if ok == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let url = icon_to_data_url(info.hIcon);
    // SAFETY: SHGFI_ICON hands us ownership of `hIcon`; it is destroyed exactly once.
    unsafe {
        let _ = DestroyIcon(info.hIcon);
    }
    url
}

/// The icon a window advertises itself (owned by the window: never destroyed here).
pub fn window_icon(hwnd: HWND) -> Option<String> {
    let mut icon = 0usize;
    // SAFETY: plain message with a timeout, so a hung window cannot block us; `icon`
    // is a writable usize that receives the result.
    unsafe {
        let mut result = 0usize;
        let _ = SendMessageTimeoutW(
            hwnd,
            WM_GETICON,
            WPARAM(ICON_BIG),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            100,
            Some(&mut result),
        );
        icon = icon.max(result);
        if icon == 0 {
            icon = GetClassLongPtrW(hwnd, GCLP_HICON);
        }
    }
    if icon == 0 {
        return None;
    }
    icon_to_data_url(HICON(icon as *mut c_void))
}

fn cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// Icon for a key (see the module doc), computed once then served from the cache.
///
/// A key is `<AppUserModelID>\n<exe path>\n<hwnd:N or empty>`; each part that exists is
/// tried in that order. The Store apps (Calculator, Sticky Notes...) only have the first.
/// Async: extracted on the icon thread, never on the main thread.
#[tauri::command]
pub async fn get_icon(key: String) -> Option<String> {
    if let Ok(cache) = cache().lock()
        && let Some(hit) = cache.get(&key)
    {
        return hit.clone();
    }
    let (reply, answer) = mpsc::channel();
    icon_thread()?.send((key, reply)).ok()?;
    tauri::async_runtime::spawn_blocking(move || answer.recv().ok().flatten())
        .await
        .ok()
        .flatten()
}

/// A request to the icon thread: the key, and where to send the answer.
type IconJob = (String, Sender<Option<String>>);

/// The thread that extracts the icons, one after the other. Extracting can take tens of
/// milliseconds per icon: in a synchronous command, it ran on the main thread and froze
/// every window (a search listing a dozen apps at once stalled for about a second).
fn icon_thread() -> Option<&'static Sender<IconJob>> {
    static THREAD: OnceLock<Option<Sender<IconJob>>> = OnceLock::new();
    THREAD
        .get_or_init(|| {
            let (sender, receiver) = mpsc::channel::<IconJob>();
            std::thread::Builder::new()
                .name("icons".into())
                .spawn(move || {
                    for (key, reply) in receiver {
                        let _ = reply.send(compute_icon(key));
                    }
                })
                .ok()
                .map(|_| sender)
        })
        .as_ref()
}

fn compute_icon(key: String) -> Option<String> {
    // Asked twice before the first answer: the second request finds it here.
    if let Ok(cache) = cache().lock()
        && let Some(hit) = cache.get(&key)
    {
        return hit.clone();
    }
    let mut parts = key.split('\n');
    let (aumid, exe, window) = (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    );
    let icon = (!aumid.is_empty())
        .then(|| shell_item_icon(&format!("shell:AppsFolder\\{aumid}")))
        .flatten()
        .or_else(|| (!exe.is_empty()).then(|| shell_item_icon(exe)).flatten())
        .or_else(|| (!exe.is_empty()).then(|| exe_icon(exe)).flatten())
        .or_else(|| {
            window
                .strip_prefix("hwnd:")
                .and_then(|id| id.parse::<isize>().ok())
                .and_then(|id| window_icon(HWND(id as *mut c_void)))
        });
    if let Ok(mut cache) = cache().lock() {
        cache.insert(key, icon.clone());
    }
    icon
}
