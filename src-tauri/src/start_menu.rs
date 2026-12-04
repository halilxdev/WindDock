//! What the Start and Search popups need: the list of installed apps (the Windows
//! "AppsFolder"), the power actions, WinDock's own actions. The popups themselves are in
//! `popups.rs`.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::mpsc;

use anyhow::{Context, Result};
use serde::Serialize;
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, IBindCtx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, SHGetKnownFolderItem, KF_FLAG_DEFAULT,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};

/// Do not open a console window for the helper programs below.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Mirrored by `StartApp` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct StartApp {
    pub name: String,
    /// AppUserModelID: launches the app (`shell:AppsFolder\<aumid>`) and gives its icon.
    pub aumid: String,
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
            (!name.is_empty() && !aumid.is_empty()).then_some(StartApp { name, aumid })
        })
        .collect();
    apps.sort_by_key(|app| app.name.to_lowercase());
    Ok(apps)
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
        receiver.recv().map_err(|err| err.to_string())?.map_err(|err| format!("{err:#}"))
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
