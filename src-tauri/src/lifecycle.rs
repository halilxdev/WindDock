//! Installed-app life cycle: closing the app from the installer, "start with Windows" in the
//! settings, and uninstalling from the settings.
//!
//! The installer and the uninstaller (`src-tauri/windows/hooks.nsh`) run `WindDock.exe --quit`
//! before they replace or delete the files. That process sets the named event
//! `Local\WindDock.Quit`; the running app then exits the normal way, which restores the native
//! taskbar (and so does its watchdog). Killing the processes instead would also kill the
//! watchdog, which has the same exe name, and could leave the taskbar hidden.

use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use tauri::AppHandle;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows::core::{PCWSTR, w};

use crate::{autostart, config::Config, native_taskbar};

/// Argument that asks the running app to quit (restoring the taskbar), then exits.
const QUIT_ARG: &str = "--quit";
/// Event the running app waits on; setting it makes the app quit.
const QUIT_EVENT: PCWSTR = w!("Local\\WindDock.Quit");
/// How long `--quit` waits for the app to be gone.
const QUIT_TIMEOUT: Duration = Duration::from_secs(6);
/// Time left to the watchdog to restore the taskbar once the app is gone (it restores twice,
/// 600 ms apart).
const WATCHDOG_GRACE: Duration = Duration::from_millis(1500);
/// The NSIS uninstaller, written next to the exe by the installer.
const UNINSTALLER: &str = "uninstall.exe";

/// A kernel handle moved to another thread.
struct SendableHandle(HANDLE);
// SAFETY: a kernel event handle can be used from any thread of the process.
unsafe impl Send for SendableHandle {}

/// App side: quits the app when another process sets the quit event.
pub fn listen_for_quit(app: &AppHandle) {
    // SAFETY: creates (or opens) a named auto-reset event; the handle is then owned by the
    // thread below for as long as the app runs, and closed by Windows when the process ends.
    let event = match unsafe { CreateEventW(None, false, false, QUIT_EVENT) } {
        Ok(event) => SendableHandle(event),
        Err(err) => {
            crate::log_error!("cannot create the quit event: {err}");
            return;
        }
    };
    let app = app.clone();
    std::thread::spawn(move || {
        let event = event;
        // SAFETY: waits on the event handle created above, which is never closed.
        if unsafe { WaitForSingleObject(event.0, INFINITE) } == WAIT_OBJECT_0 {
            // Same path as "Quit" in the Start screen: restores the taskbar on exit.
            app.exit(0);
        }
    });
}

/// Whether the quit event exists, i.e. an app is still running.
fn quit_event_exists() -> bool {
    // SAFETY: opens a handle to a named event and closes it right away.
    unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, QUIT_EVENT) {
            Ok(event) => {
                let _ = CloseHandle(event);
                true
            }
            Err(_) => false,
        }
    }
}

/// If this process was started with `--quit`: asks the running app to quit, waits for it to
/// be gone, makes sure the taskbar is shown, and returns `true` (the caller then exits).
pub fn run_if_quit() -> bool {
    if std::env::args().nth(1).as_deref() != Some(QUIT_ARG) {
        return false;
    }
    // SAFETY: opens the named event, sets it, and closes our handle (an open handle would keep
    // the event alive and hide the end of the app from the loop below).
    let signalled = unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, QUIT_EVENT) {
            Ok(event) => {
                let done = SetEvent(event).is_ok();
                let _ = CloseHandle(event);
                done
            }
            Err(_) => false,
        }
    };
    if signalled {
        let start = std::time::Instant::now();
        while quit_event_exists() && start.elapsed() < QUIT_TIMEOUT {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(WATCHDOG_GRACE);
    }
    // Last net: show the native taskbars, whatever happened above.
    native_taskbar::restore();
    true
}

/// The uninstaller of an installed copy (release build with `uninstall.exe` next to the exe).
fn uninstaller() -> Option<PathBuf> {
    if !autostart::is_active() {
        return None;
    }
    let path = std::env::current_exe().ok()?.parent()?.join(UNINSTALLER);
    path.is_file().then_some(path)
}

/// What the "WindDock" part of the General settings page shows.
#[derive(Serialize)]
pub struct LifecycleState {
    pub start_with_windows: bool,
    /// The Windows start-up entry is really written (release build).
    pub autostart_active: bool,
    /// An uninstaller was found next to the exe.
    pub can_uninstall: bool,
}

#[tauri::command]
pub fn lifecycle_state(app: AppHandle) -> Result<LifecycleState, String> {
    let config = Config::read(&app).map_err(|err| format!("{err:#}"))?;
    Ok(LifecycleState {
        start_with_windows: config.start_with_windows,
        autostart_active: autostart::is_active(),
        can_uninstall: uninstaller().is_some(),
    })
}

#[tauri::command]
pub fn set_start_with_windows(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut config = Config::read(&app).map_err(|err| format!("{err:#}"))?;
    config.start_with_windows = enabled;
    config.write(&app).map_err(|err| format!("{err:#}"))?;
    // The config watcher applies it too; doing it now makes the switch immediate.
    autostart::apply(&app);
    Ok(())
}

/// Starts the uninstaller of the installed copy, then quits (restoring the taskbar).
#[tauri::command]
pub fn start_uninstall(app: AppHandle) -> Result<(), String> {
    let path = uninstaller().ok_or("no uninstaller next to the app")?;
    std::process::Command::new(path)
        .spawn()
        .map_err(|err| format!("cannot start the uninstaller: {err}"))?;
    app.exit(0);
    Ok(())
}
