//! Talking to the Windows shell: opening pages, links and apps.

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

/// The new-issue page of the repository, where a reviewed bug report is pre-filled.
const ISSUE_URL: &str = "https://github.com/halilxdev/WindDock/issues/new?";

/// Only these targets may be opened from the frontend: Windows Settings pages and the
/// pre-filled bug report page.
fn is_allowed_target(target: &str) -> bool {
    target.starts_with("ms-settings:") || target.starts_with(ISSUE_URL)
}

/// Opens a Windows Settings page or the bug report page with the default handler.
#[tauri::command]
pub fn open_target(target: String) -> Result<(), String> {
    if !is_allowed_target(&target) {
        return Err(format!("target not allowed: {target}"));
    }
    shell_open(&target);
    Ok(())
}

/// Opens the Task Manager of the Windows folder (not any `Taskmgr.exe` found on the PATH).
#[tauri::command]
pub fn open_task_manager() {
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    shell_open(&format!(r"{windows}\System32\Taskmgr.exe"));
}

/// ShellExecute "open" on `target` (a URL, a path, or `shell:AppsFolder\<AppUserModelID>`).
pub fn shell_open(target: &str) {
    let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is NUL-terminated and outlives the call; the other string arguments
    // are static or null, which ShellExecuteW accepts.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Launches an app: by executable when we have one, else by AppUserModelID (Store apps).
#[tauri::command]
pub fn launch_app(aumid: String, exe: String) -> Result<(), String> {
    if !exe.is_empty() {
        if !exe.to_ascii_lowercase().ends_with(".exe") {
            return Err("not an executable".into());
        }
        shell_open(&exe);
    } else if !aumid.is_empty() {
        shell_open(&format!("shell:AppsFolder\\{aumid}"));
    }
    Ok(())
}
