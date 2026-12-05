//! What the Start and Search popups need: the list of installed apps (the Windows
//! "AppsFolder"), the power actions, WinDock's own actions. The popups themselves are in
//! `popups.rs`.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::mpsc;

use anyhow::{Context, Result};
use serde::Serialize;
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, IBindCtx,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT,
    SHGetKnownFolderItem, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

/// Do not open a console window for the helper programs below.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Mirrored by `StartApp` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct StartApp {
    pub name: String,
    /// AppUserModelID: launches the app (`shell:AppsFolder\<aumid>`) and gives its icon.
    /// Empty for an app found only among the installed programs.
    pub aumid: String,
    /// Executable, for an app found only among the installed programs (else empty).
    pub exe: String,
}

fn display_name(item: &IShellItem, kind: windows::Win32::UI::Shell::SIGDN) -> Option<String> {
    // SAFETY: GetDisplayName returns a COM-allocated string that we copy and free right away.
    unsafe {
        let text = item.GetDisplayName(kind).ok()?;
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast::<c_void>().cast_const()));
        copy
    }
}

/// Lists the apps. Must run on a single-threaded-apartment thread (shell objects).
fn list() -> Result<Vec<StartApp>> {
    // SAFETY: standard shell enumeration; every COM object is released when dropped.
    let items = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)
            .context("cannot open the apps folder")?;
        let enumerator: IEnumShellItems = folder
            .BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)
            .context("cannot list the apps")?;
        let mut items = Vec::new();
        loop {
            let mut batch: [Option<IShellItem>; 1] = [None];
            let mut fetched = 0u32;
            if !enumerator.Next(&mut batch, Some(&mut fetched)).is_ok() || fetched == 0 {
                break;
            }
            items.extend(batch.into_iter().flatten());
        }
        items
    };

    let mut apps: Vec<StartApp> = items
        .iter()
        .filter_map(|item| {
            let name = display_name(item, SIGDN_NORMALDISPLAY)?;
            let aumid = display_name(item, SIGDN_PARENTRELATIVEPARSING)?;
            (!name.is_empty() && !aumid.is_empty()).then_some(StartApp {
                name,
                aumid,
                exe: String::new(),
            })
        })
        .collect();
    add_installed_programs(&mut apps);
    apps.sort_by_key(|app| app.name.to_lowercase());
    Ok(apps)
}

/// Adds the apps installed without a Start menu shortcut (e.g. VS Code with that option
/// unchecked): Windows search finds them through the "Installed apps" list, so we do too.
fn add_installed_programs(apps: &mut Vec<StartApp>) {
    let names: Vec<String> = apps.iter().map(|app| app.name.to_lowercase()).collect();
    // Desktop apps without their own AppUserModelID are listed by their (known-folder) exe path.
    let mut exes: Vec<String> = apps
        .iter()
        .filter_map(|app| exe_file_name(&app.aumid))
        .collect();
    for (display_name, icon) in installed_programs() {
        let Some(exe) = program_exe(&icon) else {
            continue;
        };
        let Some(file) = exe_file_name(&exe) else {
            continue;
        };
        let name = clean_program_name(&display_name);
        let lower = name.to_lowercase();
        // Already listed: same exe, or same name (the installed name often adds a version).
        if name.is_empty()
            || exes.contains(&file)
            || names
                .iter()
                .any(|known| lower == *known || lower.starts_with(&format!("{known} ")))
        {
            continue;
        }
        exes.push(file);
        apps.push(StartApp {
            name,
            aumid: String::new(),
            exe,
        });
    }
}

/// Lower-case file name of a path ending in `.exe`.
fn exe_file_name(path: &str) -> Option<String> {
    let file = path.rsplit(['\\', '/']).next()?.to_lowercase();
    file.ends_with(".exe").then_some(file)
}

/// The app's exe from a `DisplayIcon` value (`"C:\...\App.exe",0`), if it looks like the app
/// itself and not an uninstaller or an installer cache.
fn program_exe(icon: &str) -> Option<String> {
    let path = icon
        .rsplit_once(',')
        .filter(|(_, index)| index.trim().parse::<i32>().is_ok());
    let path = path.map_or(icon, |(path, _)| path).trim().trim_matches('"');
    let lower = path.to_lowercase();
    let file = exe_file_name(&lower)?;
    let skipped = ["unins", "setup", "install", "update", "dpinst"]
        .iter()
        .any(|word| file.contains(word))
        || lower.contains("\\installer\\")
        || lower.contains("package cache");
    (!skipped && std::path::Path::new(path).is_file()).then(|| path.to_string())
}

/// "Microsoft Visual Studio Code (User)" -> "Microsoft Visual Studio Code", "App 2.4.4" -> "App".
fn clean_program_name(name: &str) -> String {
    let mut name = name.trim();
    if name.ends_with(')')
        && let Some(open) = name.rfind(" (")
    {
        name = name[..open].trim_end();
    }
    if let Some((head, last)) = name.rsplit_once(' ') {
        // A version has a dot or a "v" ("2.4.4", "v8"); a lone number is part of the name ("Game 2").
        let version = last.trim_start_matches(['v', 'V']);
        let marked = version.len() < last.len() || version.contains('.');
        if marked
            && version.starts_with(|c: char| c.is_ascii_digit())
            && version.chars().all(|c| c.is_ascii_digit() || c == '.')
        {
            name = head.trim_end();
        }
    }
    name.to_string()
}

/// `(DisplayName, DisplayIcon)` of the "Installed apps" entries (read only, HKCU and HKLM).
fn installed_programs() -> Vec<(String, String)> {
    const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    const UNINSTALL_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let roots = [
        (HKEY_CURRENT_USER, UNINSTALL),
        (HKEY_LOCAL_MACHINE, UNINSTALL),
        (HKEY_LOCAL_MACHINE, UNINSTALL_32),
    ];
    let mut found = Vec::new();
    for (root, path) in roots {
        let mut key = HKEY::default();
        // SAFETY: opens a key for reading; `key` is closed below.
        if unsafe { RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut key) }.is_err() {
            continue;
        }
        for index in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            // SAFETY: `name` is a writable buffer of `len` chars; the API null-terminates it.
            let listed = unsafe {
                RegEnumKeyExW(
                    key,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if listed.is_err() {
                break;
            }
            let sub = PCWSTR(name.as_ptr());
            // Hidden entries (runtimes, updates of another program) are not apps.
            if reg_dword(key, sub, "SystemComponent") == Some(1)
                || reg_string(key, sub, "ParentKeyName").is_some()
            {
                continue;
            }
            if let (Some(display), Some(icon)) = (
                reg_string(key, sub, "DisplayName"),
                reg_string(key, sub, "DisplayIcon"),
            ) {
                found.push((display, icon));
            }
        }
        // SAFETY: `key` was opened above and is not used afterwards.
        let _ = unsafe { RegCloseKey(key) };
    }
    found
}

pub(crate) fn reg_string(key: HKEY, sub: PCWSTR, value: &str) -> Option<String> {
    let value = HSTRING::from(value);
    let mut size = 0u32;
    // SAFETY: first call only asks for the size in bytes; `sub` is a null-terminated key name.
    unsafe { RegGetValueW(key, sub, &value, RRF_RT_REG_SZ, None, None, Some(&mut size)) }
        .ok()
        .ok()?;
    let mut buffer = vec![0u16; size as usize / 2 + 1];
    // SAFETY: `buffer` holds at least `size` bytes.
    unsafe {
        RegGetValueW(
            key,
            sub,
            &value,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    let text = String::from_utf16_lossy(&buffer[..size as usize / 2]);
    let text = text.trim_end_matches('\0').trim();
    (!text.is_empty()).then(|| text.to_string())
}

pub(crate) fn reg_dword(key: HKEY, sub: PCWSTR, value: &str) -> Option<u32> {
    let mut data = 0u32;
    let mut size = 4u32;
    // SAFETY: `data` is a 4-byte buffer and `size` says so.
    unsafe {
        RegGetValueW(
            key,
            sub,
            &HSTRING::from(value),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut data as *mut u32).cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    Some(data)
}

/// The installed apps, A to Z. Done on its own thread: shell objects need an STA thread, and
/// the worker threads of the command pool are initialised differently.
#[tauri::command]
pub async fn list_start_apps() -> Result<Vec<StartApp>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(list());
        });
        receiver
            .recv()
            .map_err(|err| err.to_string())?
            .map_err(|err| format!("{err:#}"))
    })
    .await
    .map_err(|err| err.to_string())?
}

/// Power actions, from a fixed list (the frontend sends only a name).
#[tauri::command]
pub fn power_action(action: String) -> Result<(), String> {
    let (program, args): (&str, &[&str]) = match action.as_str() {
        "lock" => ("rundll32.exe", &["user32.dll,LockWorkStation"]),
        "sleep" => ("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"]),
        "signout" => ("shutdown.exe", &["/l"]),
        "restart" => ("shutdown.exe", &["/r", "/t", "0"]),
        "shutdown" => ("shutdown.exe", &["/s", "/t", "0"]),
        _ => return Err("unknown power action".into()),
    };
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// Opens the folder that holds `config.json` (until the settings window exists).
#[tauri::command]
pub fn open_config_folder(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let dir = app.path().app_config_dir().map_err(|err| err.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    crate::shell::shell_open(&dir.to_string_lossy());
    Ok(())
}

/// Quits WindDock (the AppBar space is given back on exit).
#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_installed_program_names() {
        assert_eq!(
            clean_program_name("Microsoft Visual Studio Code (User)"),
            "Microsoft Visual Studio Code"
        );
        assert_eq!(clean_program_name("OpenCode 2.4.4"), "OpenCode");
        assert_eq!(clean_program_name("Notepad++ v8.6"), "Notepad++");
        assert_eq!(clean_program_name("Steam"), "Steam");
        assert_eq!(
            clean_program_name("Red Dead Redemption 2"),
            "Red Dead Redemption 2"
        );
    }

    #[test]
    #[ignore = "reads this machine's installed apps"]
    fn prints_installed_programs() {
        let mut apps = Vec::new();
        add_installed_programs(&mut apps);
        for app in apps {
            println!("{} | {}", app.name, app.exe);
        }
    }
}
