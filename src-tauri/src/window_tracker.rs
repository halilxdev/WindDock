//! Open windows: what to show on the bars, kept up to date by WinEvent hooks.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use anyhow::Result;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOTOWNER, GW_OWNER, GWL_EXSTYLE, GetAncestor, GetClassNameW,
    GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsIconic, IsWindow, IsWindowVisible, PostMessageW, SW_MINIMIZE, SW_RESTORE,
    SetForegroundWindow, ShowWindowAsync, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_CLOSE,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, GUID, PWSTR};

use crate::attention;
use crate::monitors::{self, MonitorInfo};

/// One entry of the taskbar. Mirrored by `WindowInfo` in `src/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WindowInfo {
    /// The window handle (HWND), as a number.
    pub id: i64,
    pub title: String,
    /// Monitor the window is on: each bar only shows the windows of its own monitor.
    pub monitor_id: String,
    /// Key to ask `get_icon` for the icon.
    pub icon_key: String,
    /// AppUserModelID of the app (empty if none) and path of its executable (empty for
    /// Store apps, whose process is ApplicationFrameHost): they identify the app.
    pub aumid: String,
    pub exe: String,
    pub active: bool,
    pub minimized: bool,
    /// The window asks for attention (its taskbar button would flash), see `attention.rs`.
    pub attention: bool,
}

#[derive(Default)]
pub struct WindowsState {
    /// Handles in the order the user first saw them: the bar does not reshuffle
    /// when focus changes.
    order: Mutex<Vec<i64>>,
    last: Mutex<Vec<WindowInfo>>,
    /// Icon key per window, computed once: looking up the app identity is not free.
    keys: Mutex<HashMap<i64, Ident>>,
}

/// Shell windows that look like normal windows but are not taskbar buttons.
const IGNORED_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

pub(crate) fn hwnd_from_id(id: i64) -> HWND {
    HWND(id as isize as *mut c_void)
}

fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: `buffer` is a writable slice; the call returns the number of chars written.
    let len = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}

fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: the attribute is a DWORD and we pass a 4-byte writable buffer.
    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    };
    result.is_ok() && cloaked != 0
}

/// The last foreground window that is not one of ours. A click on a bar makes the bar
/// the foreground window, but the app the user was working in is still "the active one".
static LAST_FOREGROUND: AtomicIsize = AtomicIsize::new(0);

/// The active app window (see `LAST_FOREGROUND`), or a null handle if there is none.
pub fn foreground_app() -> HWND {
    // SAFETY: reads the foreground window; GetAncestor tolerates any handle.
    let root = unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            fg
        } else {
            GetAncestor(fg, GA_ROOTOWNER)
        }
    };
    if !root.0.is_null() && process_id(root) != std::process::id() {
        LAST_FOREGROUND.store(root.0 as isize, Ordering::Relaxed);
        return root;
    }
    HWND(LAST_FOREGROUND.load(Ordering::Relaxed) as *mut c_void)
}

pub fn process_id(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: `pid` is a writable u32.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

/// Where `window` shows on screen: without the invisible borders Windows keeps for resizing.
fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    let mut bounds = RECT::default();
    // SAFETY: the attribute is a RECT and we pass a writable buffer of its size.
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut bounds as *mut RECT).cast::<c_void>(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()
    .map(|()| bounds)
}

fn intersects(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Whether an app window (as the dock lists them, not minimized) shows somewhere under `area`,
/// in physical screen pixels.
pub fn any_window_over(area: RECT) -> bool {
    unsafe extern "system" fn find(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the `(RECT, bool)` of the call below, alive during it.
        let (area, found) = unsafe { &mut *(lparam.0 as *mut (RECT, bool)) };
        // The cheap checks first: this runs at each frame of a dock coming out.
        // SAFETY: these calls only read properties of the handle.
        let shown = unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() };
        if shown
            && frame_bounds(hwnd).is_some_and(|bounds| intersects(&bounds, area))
            && is_taskbar_window(hwnd)
        {
            *found = true;
            return BOOL(0);
        }
        BOOL(1)
    }
    let mut search = (area, false);
    // SAFETY: `find` only dereferences the pointer to `search`, which outlives the call.
    unsafe {
        // Fails when the callback stops it early: the answer is in `search`.
        let _ = EnumWindows(
            Some(find),
            LPARAM((&mut search as *mut (RECT, bool)) as isize),
        );
    }
    search.1
}

/// The taskbar rules: visible, unowned, not a tool window (unless it asks to appear),
/// not cloaked (other virtual desktop, hidden UWP host), titled, and not one of ours.
pub(crate) fn is_taskbar_window(hwnd: HWND) -> bool {
    // SAFETY: these calls only read properties of the handle; an invalid handle makes
    // them fail, which we treat as "not a taskbar window".
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        if GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.0.is_null()) {
            return false;
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if ex_style & WS_EX_TOOLWINDOW.0 != 0 && ex_style & WS_EX_APPWINDOW.0 == 0 {
            return false;
        }
        if GetWindowTextLengthW(hwnd) == 0 {
            return false;
        }
    }
    if is_cloaked(hwnd) || process_id(hwnd) == std::process::id() {
        return false;
    }
    !IGNORED_CLASSES.contains(&class_name(hwnd).as_str())
}

pub(crate) fn exe_path(hwnd: HWND) -> Option<String> {
    // SAFETY: the process handle is closed on every path; the buffer is writable and
    // `len` carries its capacity in and the written length out.
    unsafe {
        let process =
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id(hwnd)).ok()?;
        let mut buffer = [0u16; 1024];
        let mut len = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buffer[..len as usize]))
    }
}

fn window_title(hwnd: HWND) -> String {
    use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
    let mut buffer = [0u16; 512];
    // SAFETY: `buffer` is a writable slice.
    let len = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}

/// `System.AppUserModel.ID`: the identity the shell gives an app. Store apps (Calculator,
/// Sticky Notes...) all run inside ApplicationFrameHost.exe, this tells them apart.
fn app_user_model_id(hwnd: HWND) -> Option<String> {
    const PKEY_APPUSERMODEL_ID: PROPERTYKEY = PROPERTYKEY {
        fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
        pid: 5,
    };
    // SAFETY: the property store is released by its Drop; the string returned by
    // PropVariantToStringAlloc is copied then freed with CoTaskMemFree exactly once.
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        let value = store.GetValue(&PKEY_APPUSERMODEL_ID).ok()?;
        let text = PropVariantToStringAlloc(&value).ok()?;
        let id = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast::<c_void>().cast_const()));
        id.filter(|id| !id.is_empty())
    }
}

/// Key for `get_icon`: AppUserModelID, exe path and `hwnd:N`, separated by newlines (see
/// `icons.rs`). The exe of ApplicationFrameHost is useless as an icon source, so it is
/// left out.
/// What identifies a window's app, computed once per window.
#[derive(Clone)]
struct Ident {
    aumid: String,
    exe: String,
    icon_key: String,
}

fn ident(hwnd: HWND) -> Ident {
    let aumid = app_user_model_id(hwnd).unwrap_or_default();
    let exe = exe_path(hwnd)
        .filter(|path| {
            !Path::new(path)
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("ApplicationFrameHost.exe"))
        })
        .unwrap_or_default();
    let window = if aumid.is_empty() && exe.is_empty() {
        format!("hwnd:{}", hwnd.0 as isize)
    } else {
        String::new()
    };
    Ident {
        icon_key: format!("{aumid}\n{exe}\n{window}"),
        aumid,
        exe,
    }
}

fn monitor_id_of(hwnd: HWND, monitors: &[MonitorInfo]) -> String {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is initialised with a correct `cbSize`; the monitor handle comes
    // from MonitorFromWindow with a "nearest" fallback, so it is never null.
    let rect: RECT = unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcMonitor
        } else {
            RECT::default()
        }
    };
    monitors
        .iter()
        .find(|m| m.x == rect.left && m.y == rect.top)
        .or(monitors.first())
        .map(|m| m.id.clone())
        .unwrap_or_default()
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `Vec<HWND>` we passed to EnumWindows, alive during the call.
    let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    if is_taskbar_window(hwnd) {
        list.push(hwnd);
    }
    BOOL(1)
}

/// Builds the current list, in a stable order, and remembers it.
fn snapshot(app: &AppHandle) -> Result<Vec<WindowInfo>> {
    let monitors = monitors::list(app)?;
    let mut handles: Vec<HWND> = Vec::new();
    // SAFETY: `collect` only dereferences the pointer to `handles`, which outlives the call.
    unsafe {
        let _ = EnumWindows(
            Some(collect),
            LPARAM((&mut handles as *mut Vec<HWND>) as isize),
        );
    }

    let foreground = foreground_app();

    let state = app.state::<WindowsState>();
    let mut order = state
        .order
        .lock()
        .map_err(|_| anyhow::anyhow!("order poisoned"))?;
    let ids: Vec<i64> = handles.iter().map(|h| h.0 as isize as i64).collect();
    order.retain(|id| ids.contains(id));
    for id in &ids {
        if !order.contains(id) {
            order.push(*id);
        }
    }

    let mut keys = state
        .keys
        .lock()
        .map_err(|_| anyhow::anyhow!("keys poisoned"))?;
    keys.retain(|id, _| ids.contains(id));
    attention::forget_answered();

    let list: Vec<WindowInfo> = order
        .iter()
        .map(|&id| {
            let hwnd = hwnd_from_id(id);
            let ident = keys.entry(id).or_insert_with(|| ident(hwnd)).clone();
            WindowInfo {
                id,
                title: window_title(hwnd),
                monitor_id: monitor_id_of(hwnd, &monitors),
                icon_key: ident.icon_key,
                aumid: ident.aumid,
                exe: ident.exe,
                active: hwnd == foreground,
                // SAFETY: IsIconic only reads the window state.
                minimized: unsafe { IsIconic(hwnd) }.as_bool(),
                attention: attention::is_flashing(id),
            }
        })
        .collect();
    if let Ok(mut last) = state.last.lock() {
        last.clone_from(&list);
    }
    Ok(list)
}

/// Current list, for a bar that has just loaded.
#[tauri::command]
pub fn list_windows(app: AppHandle) -> Vec<WindowInfo> {
    snapshot(&app).unwrap_or_default()
}

/// Click on a taskbar button: bring the window forward; minimise it if it already is
/// the active one (unless `toggle` is false, as from the Start screen, where a click only
/// brings forward); restore it if it was minimised.
#[tauri::command]
pub fn activate_window(
    id: i64,
    toggle: Option<bool>,
    _state: State<'_, WindowsState>,
) -> Result<(), String> {
    let hwnd = hwnd_from_id(id);
    // Only windows we list may be driven: the id comes from the frontend.
    if !is_taskbar_window(hwnd) {
        return Err("not a taskbar window".into());
    }
    // SAFETY: plain window-management calls on a handle that was just validated.
    unsafe {
        // ShowWindowAsync: this command runs on the main thread, and ShowWindow on another
        // program's window waits for that program, forever if it is hung.
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        } else if toggle.unwrap_or(true) && foreground_app() == hwnd {
            let _ = ShowWindowAsync(hwnd, SW_MINIMIZE);
        } else {
            let _ = SetForegroundWindow(hwnd);
        }
    }
    Ok(())
}

/// Asks a window to close (like its close button). Only windows we list may be closed.
#[tauri::command]
pub fn close_window(id: i64) -> Result<(), String> {
    let hwnd = hwnd_from_id(id);
    if !is_taskbar_window(hwnd) {
        return Err("not a taskbar window".into());
    }
    // SAFETY: posting WM_CLOSE to a window handle that was just validated; the window
    // decides what to do with it (it may ask to save first).
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.map_err(|e| e.to_string())
}

type Callback = Box<dyn Fn() + Send + Sync>;
static ON_EVENT: OnceLock<Callback> = OnceLock::new();

unsafe extern "system" fn on_win_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Only events about the window itself (OBJID_WINDOW = 0), not its inner controls.
    if id_object == 0
        && !hwnd.0.is_null()
        && let Some(callback) = ON_EVENT.get()
    {
        callback();
    }
}

/// Re-reads the windows shortly after a burst of events and tells the bars if anything
/// changed.
fn schedule_refresh(app: &AppHandle) {
    static PENDING: AtomicBool = AtomicBool::new(false);
    if PENDING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // SAFETY: COM must be initialised on every thread that talks to the shell.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        std::thread::sleep(Duration::from_millis(120));
        PENDING.store(false, Ordering::SeqCst);
        let previous = app
            .state::<WindowsState>()
            .last
            .lock()
            .map(|l| l.clone())
            .unwrap_or_default();
        match snapshot(&app) {
            Ok(list) if list != previous => {
                crate::usage::record_new_apps(&app, &previous, &list);
                let _ = app.emit("windows-changed", &list);
            }
            Ok(_) => {}
            Err(err) => crate::log_error!("cannot list windows: {err:#}"),
        }
    });
}

/// Installs the WinEvent hooks. Must run on the thread that runs the event loop: the
/// callbacks are delivered through its message queue.
pub fn start(app: &AppHandle) -> Result<()> {
    let handle = app.clone();
    if ON_EVENT
        .set(Box::new(move || schedule_refresh(&handle)))
        .is_err()
    {
        anyhow::bail!("window tracker already started");
    }
    // (first, last) event ids: foreground, minimise start/end, create..hide, name change,
    // cloak/uncloak (virtual desktops), end of a move or resize (another monitor).
    let ranges: [(u32, u32); 6] = [
        (0x0003, 0x0003),
        (0x0016, 0x0017),
        (0x000B, 0x000B),
        (0x8000, 0x8003),
        (0x800C, 0x800C),
        (0x8017, 0x8018),
    ];
    for (first, last) in ranges {
        // SAFETY: `on_win_event` has the WINEVENTPROC signature and never unwinds; the
        // hook lives as long as the process.
        let hook = unsafe {
            SetWinEventHook(
                first,
                last,
                None,
                Some(on_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if hook.is_invalid() {
            anyhow::bail!("SetWinEventHook failed for events {first:#x}..{last:#x}");
        }
    }
    // A flashing window raises no WinEvent. Without this the dock only misses that.
    let handle = app.clone();
    if let Err(err) = attention::watch(move || schedule_refresh(&handle)) {
        crate::log_error!("cannot watch windows asking for attention: {err:#}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_only_touches_the_area_is_not_over_it() {
        let rect = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let dock = rect(100, 1000, 900, 1070);
        assert!(!intersects(&rect(0, 0, 1920, 1000), &dock));
        assert!(!intersects(&rect(900, 900, 1200, 1100), &dock));
        assert!(intersects(&rect(800, 900, 1200, 1010), &dock));
        assert!(intersects(&rect(0, 0, 1920, 1080), &dock));
    }
}
