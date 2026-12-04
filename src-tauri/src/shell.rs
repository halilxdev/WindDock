//! Talking to the Windows shell: the Start button.

use windows::core::{w, PCWSTR};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_LWIN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                ..Default::default()
            },
        },
    }
}

/// Opens (or closes) the Windows Start menu by pressing and releasing the Windows key.
#[tauri::command]
pub fn open_start_menu() {
    press(&[VK_LWIN]);
}

/// Opens Windows Search (Win+S).
#[tauri::command]
pub fn open_search() {
    press(&[VK_LWIN, VIRTUAL_KEY(0x53)]);
}

/// Presses the keys together, then releases them in reverse order.
fn press(keys: &[VIRTUAL_KEY]) {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&vk| key(vk, false))
        .chain(keys.iter().rev().map(|&vk| key(vk, true)))
        .collect();
    // SAFETY: `inputs` is a valid slice of fully initialised INPUT structs and the size
    // argument is the size of one INPUT, as SendInput requires.
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

/// Only these targets may be opened from the frontend: Windows Settings pages and Claude.
fn is_allowed_target(target: &str) -> bool {
    target.starts_with("ms-settings:") || target.starts_with("https://claude.ai/")
}

/// Opens a Windows Settings page or a Claude URL with the default handler.
#[tauri::command]
pub fn open_target(target: String) -> Result<(), String> {
    if !is_allowed_target(&target) {
        return Err(format!("target not allowed: {target}"));
    }
    shell_open(&target);
    Ok(())
}

/// ShellExecute "open" on `target` (a URL, a path, or `shell:AppsFolder\<AppUserModelID>`).
pub fn shell_open(target: &str) {
    let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `wide` is NUL-terminated and outlives the call; the other string arguments
    // are static or null, which ShellExecuteW accepts.
    unsafe {
        ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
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
