//! The native Windows taskbar: hiding it (step 5) and, above all, getting it back.
//!
//! Hiding is `ShowWindow(SW_HIDE)` on the taskbar windows (`Shell_TrayWnd` on the primary
//! monitor, `Shell_SecondaryTrayWnd` on the others): no injection. A hidden taskbar still
//! reserves its strip of the screen (maximised windows would stop above an empty space), so the
//! taskbar is also switched to "automatically hide" with the official AppBar API
//! (`ABM_SETSTATE`), which frees the strip on every monitor; Explorer stores that setting itself
//! (see `docs/DECISIONS.md`), and it is put back like the rest. Because a
//! hidden taskbar that does not come back would be a disaster, it is only hidden with the
//! safety net in place (rule n° 1 of `AGENTS.md`):
//! - the emergency shortcut `Ctrl+Alt+Shift+F12` restores it and quits the app;
//! - it is restored when the app exits, and by the panic hook;
//! - a tiny "watchdog" process (this same executable, started with `--restore-taskbar-after`)
//!   restores it when the app dies without cleaning up (killed, crashed, `panic = "abort"`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::AppHandle;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, VK_F12,
};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetMessageW, IsWindowVisible, MSG, SW_HIDE, SW_SHOWNA, ShowWindow, WM_HOTKEY,
};
use windows::core::{PCWSTR, w};

use crate::config::Config;

/// Whether the native taskbar should currently be hidden (the watcher keeps it that way).
static WANTED_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Whether we switched the native taskbar to "automatically hide" (and must switch it back).
static AUTOHIDE_CHANGED: AtomicBool = AtomicBool::new(false);

/// Argument of the watchdog process, followed by the pid of the app to watch, then `1` if the
/// taskbar was already set to "automatically hide" before the app started, else `0`.
const WATCHDOG_ARG: &str = "--restore-taskbar-after";
/// How often the watcher checks that Windows did not show the taskbar again. Short, because an
/// "automatically hide" taskbar slides in when the mouse touches the bottom edge.
const WATCH_INTERVAL: Duration = Duration::from_millis(120);

/// Whether the native taskbar is set to "automatically hide" (`None`: no taskbar window).
fn autohide_state() -> Option<bool> {
    let tray = taskbar_windows().into_iter().next()?;
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        ..Default::default()
    };
    // SAFETY: `data` is a fully initialised APPBARDATA with a correct `cbSize`, alive for the
    // whole call; ABM_GETSTATE only reads.
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) } as u32;
    Some(state & ABS_AUTOHIDE != 0)
}

/// Switches the native taskbar to or from "automatically hide" (on every monitor at once).
fn set_autohide(on: bool) {
    let Some(tray) = taskbar_windows().into_iter().next() else {
        return;
    };
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        lParam: LPARAM(if on { ABS_AUTOHIDE as isize } else { 0 }),
        ..Default::default()
    };
    // SAFETY: same invariants as in `autohide_state`; the shell reads `lParam` as the new state.
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
}

/// Every native taskbar window (one per monitor).
fn taskbar_windows() -> Vec<HWND> {
    let mut found = Vec::new();
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut previous = None;
        // SAFETY: FindWindowExW only reads the static class name and the handle returned by
        // the previous iteration; a stale handle just ends the search.
        while let Ok(hwnd) = unsafe { FindWindowExW(None, previous, class, PCWSTR::null()) } {
            previous = Some(hwnd);
            found.push(hwnd);
        }
    }
    found
}

/// True when a native taskbar exists and is hidden by us (used to place the bars).
pub fn is_hidden() -> bool {
    WANTED_HIDDEN.load(Ordering::SeqCst)
}

fn hide_all() {
    for hwnd in taskbar_windows() {
        // SAFETY: plain window call on a handle Windows just gave us.
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

/// Shows every native taskbar again. Safe to call at any time, from any thread, even twice.
pub fn restore() {
    WANTED_HIDDEN.store(false, Ordering::SeqCst);
    if AUTOHIDE_CHANGED.swap(false, Ordering::SeqCst) {
        set_autohide(false);
    }
    for hwnd in taskbar_windows() {
        // SAFETY: plain window call on a handle Windows just gave us; SW_SHOWNA shows the
        // window without taking the focus.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        }
    }
}

/// Hides or shows the native taskbar according to `config.json` (`hide_native_taskbar`, on by
/// default). A config that cannot be read (half-edited file) changes nothing.
pub fn apply(app: &AppHandle) {
    let Ok(config) = Config::read(app) else {
        return;
    };
    let wanted = config.hide_native_taskbar;
    if wanted {
        WANTED_HIDDEN.store(true, Ordering::SeqCst);
        // Free the strip the hidden taskbar still reserves, unless the user already had it so.
        if !AUTOHIDE_CHANGED.load(Ordering::SeqCst) && autohide_state() == Some(false) {
            AUTOHIDE_CHANGED.store(true, Ordering::SeqCst);
            set_autohide(true);
        }
        hide_all();
    } else if WANTED_HIDDEN.load(Ordering::SeqCst) {
        restore();
    }
}

/// After the emergency shortcut, how long the normal exit gets before the process is ended.
const EMERGENCY_EXIT_GRACE: Duration = Duration::from_secs(3);

/// Starts the safety net and the watcher. Call once at start-up, before hiding anything.
pub fn start(app: &AppHandle) {
    // Panic hook: restore first, then let the previous hook report the panic.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        crate::log_error!("panic: {info}");
        previous(info);
    }));

    start_watchdog();
    start_emergency_shortcut(app);

    // Explorer shows the taskbar again from time to time (restart, new monitor, Win key):
    // keep it hidden for as long as it is wanted.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(WATCH_INTERVAL);
            if WANTED_HIDDEN.load(Ordering::SeqCst) {
                hide_all();
            }
        }
    });
}

/// `Ctrl+Alt+Shift+F12`: restore the taskbar and quit.
fn start_emergency_shortcut(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        // SAFETY: registers a hotkey for this thread's message queue, which it then reads.
        let registered = unsafe {
            RegisterHotKey(
                None,
                1,
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                u32::from(VK_F12.0),
            )
        };
        if registered.is_err() {
            crate::log_error!("cannot register the emergency shortcut (Ctrl+Alt+Shift+F12)");
            return;
        }
        let mut message = MSG::default();
        // SAFETY: standard message loop on this thread.
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
            if message.message == WM_HOTKEY {
                restore();
                crate::log_info!("emergency shortcut: taskbar restored, quitting");
                // A hung app never gets through `exit`: end the process anyway shortly after.
                std::thread::spawn(|| {
                    std::thread::sleep(EMERGENCY_EXIT_GRACE);
                    std::process::exit(0);
                });
                app.exit(0);
            }
        }
    });
}

/// Starts the watchdog: this same executable, detached, waiting for us to die.
///
/// It must not be a child of ours: a dev tool (or `taskkill /T`) that stops the app together
/// with its children would stop the watchdog too, and nobody would restore the taskbar. So the
/// process is created with the shell (`explorer.exe`) as its parent.
fn start_watchdog() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    // Whether the taskbar was already "automatically hide" before us: the watchdog must not
    // switch it off then. Read before anything is changed.
    let was_autohide = u8::from(autohide_state().unwrap_or(true));
    let command = format!(
        "\"{}\" {WATCHDOG_ARG} {} {was_autohide}",
        exe.display(),
        std::process::id()
    );
    if let Err(err) = spawn_as_child_of_shell(&command) {
        crate::log_error!(
            "cannot start the watchdog as a child of the shell ({err:#}): using a plain child"
        );
        spawn_plain_child(&exe, was_autohide);
    }
}

/// Fallback: a detached child of this process (it dies if the whole process tree is killed).
fn spawn_plain_child(exe: &std::path::Path, was_autohide: u8) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let _ = std::process::Command::new(exe)
        .arg(WATCHDOG_ARG)
        .arg(std::process::id().to_string())
        .arg(was_autohide.to_string())
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn();
}

/// Creates a detached process whose parent is the process that owns the native taskbar.
fn spawn_as_child_of_shell(command: &str) -> anyhow::Result<()> {
    use anyhow::Context;
    use std::ffi::c_void;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Threading::{
        CREATE_NEW_PROCESS_GROUP, CreateProcessW, DETACHED_PROCESS, DeleteProcThreadAttributeList,
        EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList,
        LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_CREATE_PROCESS, PROCESS_INFORMATION, STARTUPINFOEXW,
        STARTUPINFOW, UpdateProcThreadAttribute,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::core::PWSTR;

    /// `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS`.
    const PARENT_PROCESS_ATTRIBUTE: usize = 0x0002_0000;

    let tray = taskbar_windows()
        .into_iter()
        .next()
        .context("no taskbar window")?;
    let mut shell_pid = 0u32;
    // SAFETY: `shell_pid` is a writable u32 and `tray` a handle Windows just gave us.
    unsafe { GetWindowThreadProcessId(tray, Some(&mut shell_pid)) };
    // SAFETY: opens a handle on the shell process with the one right needed to be a parent.
    let parent = unsafe { OpenProcess(PROCESS_CREATE_PROCESS, false, shell_pid) }
        .context("cannot open the shell")?;

    // The attribute list: sized by a first call that is expected to "fail", then filled.
    let mut size = 0usize;
    // SAFETY: the first call only reports the needed size.
    let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &mut size) };
    let mut buffer = vec![0u8; size];
    let list = LPPROC_THREAD_ATTRIBUTE_LIST(buffer.as_mut_ptr().cast());
    // SAFETY: `buffer` has the size reported above and outlives every use of `list`.
    if let Err(err) = unsafe { InitializeProcThreadAttributeList(Some(list), 1, None, &mut size) } {
        // SAFETY: closes the handle opened above.
        unsafe {
            let _ = CloseHandle(parent);
        }
        return Err(anyhow::anyhow!(err).context("cannot prepare the process attributes"));
    }
    let result: anyhow::Result<()> = (|| {
        let handle: HANDLE = parent;
        // SAFETY: `handle` lives until after CreateProcessW; the size is that of a HANDLE.
        unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                PARENT_PROCESS_ATTRIBUTE,
                Some(std::ptr::from_ref(&handle).cast::<c_void>()),
                size_of::<HANDLE>(),
                None,
                None,
            )
        }
        .context("cannot set the parent process")?;

        let startup = STARTUPINFOEXW {
            StartupInfo: STARTUPINFOW {
                cb: size_of::<STARTUPINFOEXW>() as u32,
                ..Default::default()
            },
            lpAttributeList: list,
        };
        let mut line: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
        let mut info = PROCESS_INFORMATION::default();
        // SAFETY: `line` is a writable NUL-terminated command line, `startup` is a valid
        // STARTUPINFOEXW (its StartupInfo is first, as the API expects), `info` is writable.
        unsafe {
            CreateProcessW(
                None,
                Some(PWSTR(line.as_mut_ptr())),
                None,
                None,
                false,
                EXTENDED_STARTUPINFO_PRESENT | DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP,
                None,
                None,
                std::ptr::from_ref(&startup).cast::<STARTUPINFOW>(),
                &mut info,
            )
        }
        .context("cannot create the process")?;
        // SAFETY: both handles were just returned by CreateProcessW.
        unsafe {
            let _ = CloseHandle(info.hThread);
            let _ = CloseHandle(info.hProcess);
        }
        Ok(())
    })();
    // SAFETY: the list was initialised above (the early return covers the failure), and
    // nothing uses it any more.
    unsafe {
        DeleteProcThreadAttributeList(list);
        let _ = CloseHandle(parent);
    }
    result
}

/// If this process was started as the watchdog, waits for the watched process to end,
/// restores the taskbar and returns `true` (the caller then exits instead of starting the app).
pub fn run_if_watchdog() -> bool {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some(WATCHDOG_ARG) {
        return false;
    }
    let pid = args.next().and_then(|text| text.parse::<u32>().ok());
    // The taskbar was not "automatically hide" before the app: this process puts it back so.
    if args.next().as_deref() == Some("0") {
        AUTOHIDE_CHANGED.store(true, Ordering::SeqCst);
    }
    if let Some(pid) = pid {
        // SAFETY: opens a handle to wait on, closed right after the wait.
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                WaitForSingleObject(process, INFINITE);
                let _ = CloseHandle(process);
            }
        }
    }
    // Twice: the shell can re-hide a window it was told to show while it is still reacting
    // to the end of the process that hid it.
    restore();
    std::thread::sleep(std::time::Duration::from_millis(600));
    restore();
    true
}
