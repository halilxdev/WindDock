//! The wallpapers chosen in the settings: a built-in one or a picture of the user's, drawn by
//! the page at the exact size of each monitor, then given to Windows through the documented
//! `IDesktopWallpaper` (no registry write of our own). Before the first change on a monitor,
//! its picture is copied aside: without that copy nothing changes, and "restore" (or the
//! uninstaller, with `--restore-wallpaper`) puts it back.
//!
//! Everything lives in `%LOCALAPPDATA%\<identifier>\wallpapers`: `state.json`, the pictures
//! given to Windows (`render-*`), the copies of the previous ones (`before-*`) and the imported
//! ones (`custom-*`). No path is ever logged or sent to a page.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::UI::Shell::{
    DESKTOP_WALLPAPER_POSITION, DSS_SLIDESHOW, DWPOS_FILL, DWPOS_SPAN, DWPOS_TILE,
    IDesktopWallpaper,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};
use windows::core::PCWSTR;

use crate::media::data_url;
use crate::monitors::{self, MonitorInfo};
use crate::wallpaper::{attached, device_at, picture_of, wide, with_wallpaper};

/// The uninstaller runs the app with this argument, before removing it.
const RESTORE_ARG: &str = "--restore-wallpaper";
/// As in `tauri.conf.json`: the uninstaller's run has no Tauri app to ask.
const IDENTIFIER: &str = "com.winddock.app";
const FOLDER: &str = "wallpapers";
const STATE_FILE: &str = "state.json";
/// A one-pixel picture of the desktop's colour (see `swatch`).
const SWATCH_FILE: &str = "before-colour.bmp";
/// Largest picture imported or given to Windows.
const MAX_BYTES: u64 = 30 * 1024 * 1024;
/// Pictures the page can draw.
const EXTENSIONS: [&str; 4] = ["jpg", "png", "webp", "bmp"];

/// One change of wallpaper at a time (the settings and the docks can both ask).
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct State {
    /// By monitor device path: what WindDock put there.
    applied: BTreeMap<String, Applied>,
    /// By monitor device path: what was there before.
    before: BTreeMap<String, Before>,
    /// How Windows laid the pictures out, if WindDock had to change it.
    position: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Applied {
    /// `builtin:<id>` or `custom:<name>.<extension>`.
    source: String,
    /// The size it was drawn at: another size means drawing it again.
    width: u32,
    height: u32,
    /// For a wallpaper that follows the time of day, the moment it shows (0 for a still one).
    #[serde(default)]
    moment: u32,
    file: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Before {
    /// The picture; None for a plain colour.
    picture: Option<PathBuf>,
    /// Our copy of it, in case it moves or was Windows' own cache.
    copy: Option<PathBuf>,
}

/// Mirrored by `WallpaperGallery` in `src/types.ts`.
#[derive(Debug, Serialize)]
pub struct Gallery {
    pub monitors: Vec<GalleryMonitor>,
    /// A monitor shows a picture of ours: the previous one can be put back.
    pub can_restore: bool,
    /// Windows runs a slideshow, which choosing a picture stops.
    pub slideshow: bool,
}

#[derive(Debug, Serialize)]
pub struct GalleryMonitor {
    pub id: String,
    /// Physical pixels: the size to draw at.
    pub width: u32,
    pub height: u32,
    /// What WindDock put there and still shows.
    pub source: Option<String>,
}

/// A picture to draw again: the monitor changed size, or the time of day moved on.
#[derive(Debug, Serialize)]
pub struct Stale {
    /// The monitor's id, as everywhere in WindDock.
    pub id: String,
    pub source: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize)]
pub struct Imported {
    pub source: String,
    /// Data URL of the picture, for the page to draw.
    pub image: String,
}

fn hash_of(value: impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

/// Whether `path` is one of the pictures WindDock drew and gave to Windows.
fn is_render(dir: &Path, path: &str) -> bool {
    let path = Path::new(path);
    path.parent().is_some_and(|parent| same_path(parent, dir))
        && path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("render-"))
}

/// Windows' own cached copies: the next wallpaper overwrites them.
fn is_cache(path: &Path) -> bool {
    path.to_string_lossy()
        .to_ascii_lowercase()
        .contains(r"\microsoft\windows\themes\")
}

/// A source a page may name.
fn is_source(source: &str) -> bool {
    let plain = |text: &str| {
        !text.is_empty()
            && text.len() <= 64
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    match source.split_once(':') {
        Some(("builtin", id)) => plain(id),
        Some(("custom", file)) => file
            .split_once('.')
            .is_some_and(|(name, extension)| plain(name) && EXTENSIONS.contains(&extension)),
        _ => false,
    }
}

/// The extension a picture should have, from its first bytes.
fn extension_of(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("webp"),
        [b'B', b'M', ..] => Some("bmp"),
        _ => None,
    }
}

fn folder(app: &AppHandle) -> Result<PathBuf> {
    let dir = app
        .path()
        .app_local_data_dir()
        .context("no data folder")?
        .join(FOLDER);
    std::fs::create_dir_all(&dir).context("cannot create the wallpaper folder")?;
    Ok(dir)
}

/// An unreadable state is an error, never an empty one: it holds the way back.
fn load(dir: &Path) -> Result<State> {
    match std::fs::read_to_string(dir.join(STATE_FILE)) {
        Ok(text) => serde_json::from_str(&text).context("the wallpaper state is unreadable"),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(State::default()),
        Err(err) => Err(err).context("cannot read the wallpaper state"),
    }
}

fn save(dir: &Path, state: &State) -> Result<()> {
    let temporary = dir.join("state.tmp");
    std::fs::write(&temporary, serde_json::to_string_pretty(state)?)
        .context("cannot write the wallpaper state")?;
    std::fs::rename(&temporary, dir.join(STATE_FILE)).context("cannot write the wallpaper state")
}

/// Copies the picture a monitor shows into our folder. No copy, no change.
fn keep(dir: &Path, name: &str, picture: Option<&str>) -> Result<Before> {
    let Some(picture) = picture else {
        return Ok(Before::default());
    };
    let picture = PathBuf::from(picture);
    let extension = picture
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|ext| ext.len() <= 4 && ext.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("jpg");
    let copy = dir.join(format!("before-{name}.{extension}"));
    // A previous restore may have left Windows on our copy: copying it onto itself would
    // empty it.
    if !same_path(&picture, &copy) {
        // The code the settings page turns into a message.
        std::fs::copy(&picture, &copy).context("no-way-back")?;
    }
    Ok(Before {
        picture: Some(picture),
        copy: Some(copy),
    })
}

fn set(wallpaper: &IDesktopWallpaper, device: &str, file: &Path) -> Result<()> {
    let device = wide(device);
    let file = wide(&file.to_string_lossy());
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe { wallpaper.SetWallpaper(PCWSTR(device.as_ptr()), PCWSTR(file.as_ptr())) }
        .context("Windows refused the picture")
}

/// A copy of what a screen shows; None if that is a picture of ours, already remembered.
fn remember(wallpaper: &IDesktopWallpaper, dir: &Path, device: &str) -> Result<Option<Before>> {
    let current = picture_of(wallpaper, device).context("no-way-back")?;
    if current.as_deref().is_some_and(|path| is_render(dir, path)) {
        return Ok(None);
    }
    keep(dir, &hash_of(device), current.as_deref()).map(Some)
}

/// Puts `applied.file` on the monitor `device`, after keeping aside what it showed if that was
/// not ours. The way back is written down before anything changes.
fn put(
    wallpaper: &IDesktopWallpaper,
    dir: &Path,
    state: &mut State,
    device: &str,
    applied: Applied,
) -> Result<()> {
    // The other screens are remembered before the first change too: changing one can make
    // Windows rewrite its own copies of what the others show.
    for (other, _) in attached(wallpaper)? {
        if other == device || state.before.contains_key(&other) {
            continue;
        }
        match remember(wallpaper, dir, &other) {
            Ok(Some(before)) => {
                state.before.insert(other, before);
            }
            Ok(None) => {}
            Err(err) => crate::log_error!("cannot keep another screen's wallpaper: {err:#}"),
        }
    }
    // Without a copy of this one, nothing changes.
    if let Some(before) = remember(wallpaper, dir, device)? {
        state.before.insert(device.to_string(), before);
    }
    // One picture per monitor needs a layout that does not spread one over all of them.
    // SAFETY: a plain read on a live interface.
    let position = unsafe { wallpaper.GetPosition() }.context("cannot read the layout")?;
    let spread = position == DWPOS_SPAN || position == DWPOS_TILE;
    if spread {
        state.position.get_or_insert(position.0);
    }
    save(dir, state)?;
    if spread {
        // SAFETY: a documented value on a live interface.
        unsafe { wallpaper.SetPosition(DWPOS_FILL) }.context("cannot change the layout")?;
    }
    set(wallpaper, device, &applied.file)?;
    state.applied.insert(device.to_string(), applied);
    save(dir, state)
}

/// Removes a picture just written, unless a screen shows it all the same. A wallpaper that
/// follows the time tries again every minute: nothing may pile up when Windows refuses.
fn discard(wallpaper: &IDesktopWallpaper, file: &Path) {
    let shown = attached(wallpaper)
        .unwrap_or_default()
        .iter()
        .any(|(device, _)| {
            picture_of(wallpaper, device)
                .ok()
                .flatten()
                .is_some_and(|path| same_path(Path::new(&path), file))
        });
    if !shown {
        let _ = std::fs::remove_file(file);
    }
}

/// The file to give back: the picture they had, or our copy of it if it moved or was Windows'
/// own cache (which our change overwrote). None for a plain colour, or if both are gone.
fn original(before: &Before) -> Option<&Path> {
    before
        .picture
        .as_deref()
        .filter(|path| path.is_file() && !is_cache(path))
        .or(before.copy.as_deref().filter(|path| path.is_file()))
}

/// Back to the plain colour on every monitor, as choosing "Solid color" in Windows does.
fn show_plain_colour() -> Result<()> {
    let empty = [0u16];
    // SAFETY: an empty NUL-terminated path, which only turns the background picture off.
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(empty.as_ptr().cast_mut().cast::<c_void>()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .context("cannot go back to the plain colour")
}

/// A one-pixel 24-bit BMP of a `COLORREF`: in any layout it looks like the plain colour, which
/// lets one monitor go back to it while another keeps a picture.
fn swatch(colorref: u32) -> Vec<u8> {
    let [red, green, blue, _] = colorref.to_le_bytes();
    let mut bytes = Vec::with_capacity(58);
    bytes.extend(b"BM");
    bytes.extend(58u32.to_le_bytes()); // size of the file
    bytes.extend([0; 4]);
    bytes.extend(54u32.to_le_bytes()); // where the pixels start
    bytes.extend(40u32.to_le_bytes()); // size of this header
    bytes.extend(1i32.to_le_bytes()); // width
    bytes.extend(1i32.to_le_bytes()); // height
    bytes.extend(1u16.to_le_bytes()); // planes
    bytes.extend(24u16.to_le_bytes()); // bits per pixel
    bytes.extend([0; 24]); // no compression, the rest unused
    bytes.extend([blue, green, red, 0]); // the pixel, padded to four bytes
    bytes
}

/// Puts back what was there before on every monitor still showing a picture of ours. A monitor
/// whose picture the user changed since keeps theirs; an unplugged one stays remembered.
fn put_back(wallpaper: &IDesktopWallpaper, dir: &Path, state: &mut State) -> Result<()> {
    let mut ours = Vec::new();
    // Monitors with nothing left to do, whose memory can go.
    let mut settled = Vec::new();
    let mut other_pictures = false;
    let mut failure = None;
    for (device, _) in attached(wallpaper)? {
        match picture_of(wallpaper, &device) {
            Ok(Some(path)) if is_render(dir, &path) => ours.push(device),
            Ok(picture) => {
                other_pictures |= picture.is_some();
                settled.push(device);
            }
            Err(err) => failure = Some(err),
        }
    }

    let mut plain = Vec::new();
    for device in ours {
        // Windows may have carried our picture to a monitor we never changed.
        let Some(before) = state.before.get(&device).or(state.before.values().next()) else {
            continue;
        };
        match original(before) {
            Some(file) => match set(wallpaper, &device, file) {
                Ok(()) => {
                    other_pictures = true;
                    settled.push(device);
                }
                Err(err) => failure = Some(err),
            },
            None if before.picture.is_none() => plain.push(device),
            None => failure = Some(anyhow!("the previous picture is gone")),
        }
    }
    if !plain.is_empty() {
        if other_pictures || failure.is_some() {
            // SAFETY: a plain read on a live interface.
            let color = unsafe { wallpaper.GetBackgroundColor() }?.0;
            let file = dir.join(SWATCH_FILE);
            std::fs::write(&file, swatch(color)).context("cannot write the colour")?;
            for device in &plain {
                set(wallpaper, device, &file)?;
            }
        } else {
            show_plain_colour()?;
        }
        settled.append(&mut plain);
    }

    if let Some(position) = state.position.take() {
        // SAFETY: the value Windows itself gave before.
        unsafe { wallpaper.SetPosition(DESKTOP_WALLPAPER_POSITION(position)) }
            .context("cannot restore the layout")?;
    }
    for device in settled {
        state.before.remove(&device);
        state.applied.remove(&device);
    }
    save(dir, state)?;
    failure.map_or(Ok(()), Err)
}

/// Removes the drawn and imported pictures nothing refers to any more. The copies of the
/// previous wallpapers stay: Windows may be showing one.
fn tidy(dir: &Path, state: &State, keep_source: Option<&str>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let used = if name.starts_with("render-") {
            state
                .applied
                .values()
                .any(|applied| same_path(&applied.file, &entry.path()))
        } else if let Some(custom) = name.strip_prefix("custom-") {
            let source = format!("custom:{custom}");
            keep_source == Some(source.as_str())
                || state.applied.values().any(|a| a.source == source)
        } else {
            true
        };
        if !used {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn monitor(app: &AppHandle, id: &str) -> Result<MonitorInfo> {
    monitors::list(app)?
        .into_iter()
        .find(|monitor| monitor.id == id)
        .context("unknown monitor")
}

fn gallery(app: &AppHandle) -> Result<Gallery> {
    let dir = folder(app)?;
    let state = load(&dir)?;
    let list = monitors::list(app)?;
    with_wallpaper(move |wallpaper| {
        let mut can_restore = false;
        let mut found = Vec::new();
        for monitor in list {
            let device = device_at(wallpaper, monitor.x, monitor.y)?;
            let shows_ours = device
                .as_deref()
                .and_then(|device| picture_of(wallpaper, device).ok().flatten())
                .is_some_and(|path| is_render(&dir, &path));
            can_restore |= shows_ours;
            let source = device
                .filter(|_| shows_ours)
                .and_then(|device| state.applied.get(&device))
                .map(|applied| applied.source.clone());
            found.push(GalleryMonitor {
                id: monitor.id,
                width: monitor.width,
                height: monitor.height,
                source,
            });
        }
        // SAFETY: a plain read on a live interface.
        let slideshow =
            unsafe { wallpaper.GetStatus() }.is_ok_and(|status| status.0 & DSS_SLIDESHOW.0 != 0);
        Ok(Gallery {
            monitors: found,
            can_restore,
            slideshow,
        })
    })
}

fn apply(
    app: &AppHandle,
    monitor_id: &str,
    source: &str,
    moment: u32,
    picture: &[u8],
) -> Result<()> {
    ensure!(is_source(source), "unknown wallpaper");
    ensure!(
        extension_of(picture) == Some("jpg") && picture.len() as u64 <= MAX_BYTES,
        "not a picture"
    );
    let target = monitor(app, monitor_id)?;
    let _guard = LOCK
        .lock()
        .map_err(|_| anyhow!("a wallpaper change failed"))?;
    let dir = folder(app)?;
    let mut state = load(&dir)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("the clock is before 1970")?
        .as_millis();
    // A new name each time, or Windows would not read the file again.
    let file = dir.join(format!("render-{}-{now}.jpg", hash_of(monitor_id)));
    std::fs::write(&file, picture).context("cannot write the picture")?;
    let applied = Applied {
        source: source.to_string(),
        width: target.width,
        height: target.height,
        moment,
        file,
    };
    let work_dir = dir.clone();
    let state = with_wallpaper(move |wallpaper| {
        let file = applied.file.clone();
        let done = device_at(wallpaper, target.x, target.y)
            .and_then(|device| device.context("Windows does not know this monitor"))
            .and_then(|device| put(wallpaper, &work_dir, &mut state, &device, applied));
        if done.is_err() {
            discard(wallpaper, &file);
        }
        done.map(|()| state)
    })?;
    tidy(&dir, &state, Some(source));
    let _ = app.emit("wallpaper-changed", ());
    Ok(())
}

fn restore(dir: &Path) -> Result<()> {
    let _guard = LOCK
        .lock()
        .map_err(|_| anyhow!("a wallpaper change failed"))?;
    let mut state = load(dir)?;
    if state.before.is_empty() {
        return Ok(());
    }
    let work_dir = dir.to_path_buf();
    let state = with_wallpaper(move |wallpaper| {
        put_back(wallpaper, &work_dir, &mut state)?;
        Ok(state)
    })?;
    tidy(dir, &state, None);
    Ok(())
}

/// If this process was started by the uninstaller to give the wallpaper back: does it and
/// returns `true` (the caller then exits).
pub fn run_if_restore() -> bool {
    if std::env::args().nth(1).as_deref() != Some(RESTORE_ARG) {
        return false;
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let dir = PathBuf::from(local).join(IDENTIFIER).join(FOLDER);
        if dir.is_dir()
            && let Err(err) = restore(&dir)
        {
            crate::log_error!("cannot restore the wallpaper: {err:#}");
        }
    }
    true
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|err| err.to_string())?
        .map_err(|err| format!("{err:#}"))
}

#[tauri::command]
pub async fn wallpaper_gallery(app: AppHandle) -> Result<Gallery, String> {
    blocking(move || gallery(&app)).await
}

/// The body is the picture, drawn by the page as a JPEG at the monitor's size; the headers
/// `monitor` and `source` say where it goes and what it is, and `moment` the time of day it
/// shows, for a wallpaper that follows it.
#[tauri::command]
pub async fn apply_wallpaper(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let InvokeBody::Raw(picture) = request.body() else {
        return Err("the picture is missing".into());
    };
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string)
    };
    let (Some(monitor), Some(source)) = (header("monitor"), header("source")) else {
        return Err("the monitor or the source is missing".into());
    };
    let moment = header("moment")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let picture = picture.clone();
    blocking(move || apply(&app, &monitor, &source, moment, &picture)).await
}

#[tauri::command]
pub async fn restore_wallpapers(app: AppHandle) -> Result<(), String> {
    blocking(move || {
        restore(&folder(&app)?)?;
        let _ = app.emit("wallpaper-changed", ());
        Ok(())
    })
    .await
}

/// Asks for a picture of the user's and keeps a copy of it; None if they cancel.
#[tauri::command]
pub async fn import_wallpaper(
    app: AppHandle,
    window: WebviewWindow,
    title: String,
    filter_label: String,
) -> Result<Option<Imported>, String> {
    let owner = window.hwnd().map_err(|err| err.to_string())?;
    let Some(path) = crate::file_dialog::pick_picture(owner, &title, &filter_label) else {
        return Ok(None);
    };
    blocking(move || {
        let size = std::fs::metadata(&path)
            .context("cannot read the picture")?
            .len();
        ensure!(size <= MAX_BYTES, "too-big");
        let bytes = std::fs::read(&path).context("cannot read the picture")?;
        let extension = extension_of(&bytes).context("not-a-picture")?;
        let name = format!("{}.{extension}", hash_of(&bytes));
        std::fs::write(folder(&app)?.join(format!("custom-{name}")), &bytes)
            .context("cannot keep the picture")?;
        Ok(Some(Imported {
            source: format!("custom:{name}"),
            image: data_url(&bytes),
        }))
    })
    .await
}

/// An imported picture, to draw it again.
#[tauri::command]
pub async fn custom_wallpaper(app: AppHandle, source: String) -> Result<String, String> {
    blocking(move || {
        ensure!(is_source(&source), "unknown wallpaper");
        let name = source
            .strip_prefix("custom:")
            .context("not an imported picture")?;
        let bytes = std::fs::read(folder(&app)?.join(format!("custom-{name}")))
            .context("the imported picture is gone")?;
        Ok(data_url(&bytes))
    })
    .await
}

/// Whether a picture made as `applied` no longer fits: another size, or, for one that follows
/// the time of day, another moment.
fn outdated(applied: &Applied, width: u32, height: u32, moment: u32) -> bool {
    (applied.width, applied.height) != (width, height)
        || (applied.moment != 0 && applied.moment != moment)
}

/// The monitors the dock of `own` keeps up to date: its own, and, for the first dock, those
/// that have none.
fn looked_after<'a>(own: &str, all: &[&'a str], docked: &[&str]) -> Vec<&'a str> {
    let first = docked.iter().min() == Some(&own);
    all.iter()
        .copied()
        .filter(|id| *id == own || (first && !docked.contains(id)))
        .collect()
}

/// The pictures the dock of a monitor should draw again, ours being outdated there. Nothing
/// under a full-screen window (a game may change the resolution for its own time), and, for a
/// screen without a dock, nothing while any screen is full screen.
#[tauri::command]
pub async fn stale_wallpapers(
    app: AppHandle,
    monitor_id: String,
    moment: u32,
) -> Result<Vec<Stale>, String> {
    blocking(move || {
        let dir = folder(&app)?;
        let state = load(&dir)?;
        if state.applied.is_empty() {
            return Ok(Vec::new());
        }
        let monitors = monitors::list(&app)?;
        let label = |id: &str| format!("{}{id}", crate::bars::LABEL_PREFIX);
        let docked: Vec<&str> = monitors
            .iter()
            .map(|monitor| monitor.id.as_str())
            .filter(|id| app.get_webview_window(&label(id)).is_some())
            .collect();
        let full_screen = docked
            .iter()
            .any(|id| crate::fullscreen::is_covered(&label(id)));
        let all: Vec<&str> = monitors.iter().map(|monitor| monitor.id.as_str()).collect();
        let targets: Vec<MonitorInfo> = looked_after(&monitor_id, &all, &docked)
            .into_iter()
            .filter(|id| {
                if docked.contains(id) {
                    !crate::fullscreen::is_covered(&label(id))
                } else {
                    !full_screen
                }
            })
            .filter_map(|id| monitors.iter().find(|monitor| monitor.id == id).cloned())
            .collect();
        with_wallpaper(move |wallpaper| {
            let mut stale = Vec::new();
            for target in targets {
                let Some(device) = device_at(wallpaper, target.x, target.y)? else {
                    continue;
                };
                let ours =
                    picture_of(wallpaper, &device)?.is_some_and(|path| is_render(&dir, &path));
                let applied = state
                    .applied
                    .get(&device)
                    .filter(|a| ours && outdated(a, target.width, target.height, moment));
                if let Some(applied) = applied {
                    stale.push(Stale {
                        id: target.id,
                        source: applied.source.clone(),
                        width: target.width,
                        height: target.height,
                    });
                }
            }
            Ok(stale)
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_forms_of_sources_pass() {
        assert!(is_source("builtin:dunes"));
        assert!(is_source("custom:0123abcd.png"));
        for bad in [
            "dunes",
            "builtin:",
            "builtin:../x",
            "custom:a.exe",
            "custom:..\\a.jpg",
            "file:a",
        ] {
            assert!(!is_source(bad), "{bad}");
        }
    }

    #[test]
    fn pictures_are_known_by_their_first_bytes() {
        assert_eq!(extension_of(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(extension_of(b"\x89PNG\r\n"), Some("png"));
        assert_eq!(extension_of(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(extension_of(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(extension_of(b"MZ"), None);
    }

    #[test]
    fn only_our_drawn_pictures_count_as_ours() {
        let dir = Path::new(r"C:\data\wallpapers");
        assert!(is_render(dir, r"c:\DATA\wallpapers\render-a-1.jpg"));
        assert!(!is_render(dir, r"C:\data\wallpapers\before-a.jpg"));
        assert!(!is_render(dir, r"C:\Pictures\render-a-1.jpg"));
        assert!(is_cache(Path::new(
            r"C:\x\Microsoft\Windows\Themes\TranscodedWallpaper"
        )));
        assert!(!is_cache(Path::new(r"C:\Windows\Web\Wallpaper\img0.jpg")));
    }

    #[test]
    fn the_copy_of_the_previous_wallpaper_is_never_emptied() {
        let dir = std::env::temp_dir().join(format!("winddock-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary folder");
        let original = dir.join("holiday.jpg");
        std::fs::write(&original, b"picture").expect("write");

        let before = keep(&dir, "a", original.to_str()).expect("a copy");
        let copy = before.copy.expect("copied");
        assert_eq!(std::fs::read(&copy).expect("read"), b"picture");
        // Windows left on the copy itself (after a restore): still whole.
        keep(&dir, "a", copy.to_str()).expect("kept as it is");
        assert_eq!(std::fs::read(&copy).expect("read"), b"picture");
        // A picture that cannot be copied stops the change.
        assert!(keep(&dir, "b", Some(r"C:\no\such\picture.jpg")).is_err());
        assert_eq!(keep(&dir, "c", None).expect("a colour"), Before::default());

        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn the_state_is_written_and_read_back_whole() {
        let dir = std::env::temp_dir().join(format!("winddock-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary folder");
        assert_eq!(load(&dir).expect("none yet"), State::default());

        let mut state = State {
            position: Some(DWPOS_SPAN.0),
            ..State::default()
        };
        state.applied.insert(
            "monitor".into(),
            Applied {
                source: "builtin:dunes".into(),
                width: 1440,
                height: 2560,
                moment: 0,
                file: dir.join("render-a-1.jpg"),
            },
        );
        save(&dir, &state).expect("saved");
        assert_eq!(load(&dir).expect("read back"), state);
        std::fs::write(dir.join(STATE_FILE), "{ broken").expect("write");
        assert!(load(&dir).is_err(), "never taken for empty");

        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn the_original_comes_before_the_copy_unless_it_is_gone_or_a_cache() {
        let dir = std::env::temp_dir().join(format!("winddock-back-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary folder");
        let (picture, copy) = (dir.join("holiday.jpg"), dir.join("before-a.jpg"));
        std::fs::write(&picture, b"1").expect("write");
        std::fs::write(&copy, b"2").expect("write");
        let mut before = Before {
            picture: Some(picture.clone()),
            copy: Some(copy.clone()),
        };
        assert_eq!(original(&before), Some(picture.as_path()));
        std::fs::remove_file(&picture).expect("removed");
        assert_eq!(original(&before), Some(copy.as_path()));
        before.picture = Some(PathBuf::from(
            r"C:\x\Microsoft\Windows\Themes\Transcoded_000",
        ));
        assert_eq!(original(&before), Some(copy.as_path()));
        assert_eq!(original(&Before::default()), None, "a plain colour");

        std::fs::remove_dir_all(&dir).expect("clean up");
    }

    #[test]
    fn the_swatch_is_a_one_pixel_bmp_of_the_colour() {
        // COLORREF 0x00BBGGRR; a BMP stores blue, green, red.
        let bytes = swatch(0x00_33_66_99);
        assert_eq!(bytes.len(), 58);
        assert_eq!(extension_of(&bytes), Some("bmp"));
        assert_eq!(&bytes[54..57], &[0x33, 0x66, 0x99]);
    }

    #[test]
    fn a_picture_is_drawn_again_for_another_size_or_moment() {
        let mut applied = Applied {
            source: "builtin:dunes".into(),
            width: 2560,
            height: 1440,
            moment: 0,
            file: PathBuf::new(),
        };
        assert!(
            !outdated(&applied, 2560, 1440, 42),
            "still pictures ignore time"
        );
        assert!(outdated(&applied, 1440, 2560, 42), "the screen was turned");
        applied.moment = 41;
        assert!(outdated(&applied, 2560, 1440, 42));
        assert!(!outdated(&applied, 2560, 1440, 41));
        // A state written before there were moments is a still picture.
        let old = r#"{"source":"builtin:dunes","width":1,"height":1,"file":"a.jpg"}"#;
        assert_eq!(
            serde_json::from_str::<Applied>(old).expect("read").moment,
            0
        );
    }

    #[test]
    fn the_first_dock_looks_after_the_screens_without_one() {
        let all = ["display1", "display2", "display3"];
        let docked = ["display3", "display2"];
        assert_eq!(
            looked_after("display2", &all, &docked),
            ["display1", "display2"]
        );
        assert_eq!(looked_after("display3", &all, &docked), ["display3"]);
        assert_eq!(looked_after("display1", &all, &all), ["display1"]);
    }

    #[test]
    fn the_identifier_is_the_one_of_the_app() {
        let config = include_str!("../tauri.conf.json");
        assert!(config.contains(&format!("\"identifier\": \"{IDENTIFIER}\"")));
    }

    /// Reads the real desktop through the same path as the settings, changing nothing: run by
    /// hand with `cargo test wallpaper -- --ignored`.
    #[test]
    #[ignore]
    fn windows_tells_the_layout_and_the_slideshow() {
        let (device, position, status) = with_wallpaper(|wallpaper| {
            let device = device_at(wallpaper, 0, 0)?;
            // SAFETY: plain reads on a live interface.
            let (position, status) = unsafe { (wallpaper.GetPosition()?, wallpaper.GetStatus()?) };
            Ok((device.is_some(), position.0, status.0))
        })
        .expect("the desktop answers");
        assert!(device, "the main monitor is known");
        println!("layout {position}, slideshow state {status}");
    }
}
