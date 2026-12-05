//! "Start with Windows": a scheduled task named `WindDock`, triggered when the current user
//! signs in, that starts the exe.
//!
//! It used to be the `WindDock` value of `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
//! but Windows starts those programs some 20 s after sign-in on purpose; a logon task starts
//! within seconds (see `docs/DECISIONS.md`). The old value is removed when found. The task is
//! the user's own (no admin right, created with Windows' own `schtasks.exe`), follows
//! `start_with_windows` in `config.json` (on by default), is removed by the uninstaller, and
//! is only touched by release builds, so `tauri dev` never registers the development exe.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use tauri::AppHandle;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyValueW};
use windows::core::{PCWSTR, w};

use crate::config::Config;

/// The old start-up entry: the `Run` key of the current user and our value in it.
const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE_NAME: PCWSTR = w!("WindDock");
/// The scheduled task (the product name, as the NSIS uninstaller expects).
const TASK_NAME: &str = "WindDock";
/// Starts a console program without opening a console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// What was last applied, so that a config change unrelated to start-up does nothing.
static APPLIED: Mutex<Option<bool>> = Mutex::new(None);

/// Escapes the characters XML does not allow in text.
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The task definition: at sign-in of `user`, start `exe` with that user's normal rights,
/// normal priority (tasks default to below normal) and no time limit (the default is 72 h).
fn task_xml(user: &str, exe: &str) -> String {
    let user = xml_escape(user);
    let exe = xml_escape(exe);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts WindDock when you sign in.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command></Exec></Actions>
</Task>
"#
    )
}

/// Runs `schtasks.exe` with `args`, without a console window.
fn schtasks(args: &[&str]) -> Result<bool> {
    let status = Command::new("schtasks.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("cannot run schtasks.exe")?;
    Ok(status.success())
}

fn create_task() -> Result<()> {
    let exe = std::env::current_exe().context("cannot find the exe path")?;
    let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        (Ok(domain), Ok(name)) => format!("{domain}\\{name}"),
        _ => bail!("cannot find the user name"),
    };
    // schtasks reads the XML from a file, in UTF-16 with a byte order mark.
    let path = std::env::temp_dir().join("winddock-task.xml");
    let mut bytes = vec![0xFF, 0xFE];
    for unit in task_xml(&user, &exe.display().to_string()).encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(&path, bytes).context("cannot write the task file")?;
    let path_text = path.display().to_string();
    let created = schtasks(&["/Create", "/TN", TASK_NAME, "/XML", &path_text, "/F"]);
    let _ = std::fs::remove_file(&path);
    if !created? {
        bail!("schtasks could not create the task");
    }
    Ok(())
}

fn delete_task() -> Result<()> {
    // Fails when there is no task: nothing to do then.
    schtasks(&["/Delete", "/TN", TASK_NAME, "/F"])?;
    Ok(())
}

/// Removes the `Run` value older versions wrote (it would start a second, late copy).
fn delete_run_value() -> Result<()> {
    // SAFETY: only static, null-terminated strings are passed.
    let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME) };
    if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
        bail!("cannot remove the Run value: {status:?}");
    }
    Ok(())
}

/// Whether this build touches the start-up entry at all (release builds only).
pub fn is_active() -> bool {
    !cfg!(debug_assertions)
}

/// Makes the task follow `start_with_windows`. Called at start-up and when `config.json`
/// changes. A config that cannot be read changes nothing. The work runs on its own thread so
/// that start-up does not wait for `schtasks.exe`.
pub fn apply(app: &AppHandle) {
    if !is_active() {
        return;
    }
    let Ok(config) = Config::read(app) else {
        return;
    };
    let wanted = config.start_with_windows;
    std::thread::spawn(move || {
        let Ok(mut applied) = APPLIED.lock() else {
            return;
        };
        if *applied == Some(wanted) {
            return;
        }
        if let Err(err) = delete_run_value() {
            crate::log_error!("start with Windows: {err:#}");
        }
        // At start-up the task is written again even if it exists: the exe may have moved.
        let result = if wanted { create_task() } else { delete_task() };
        match result {
            Ok(()) => *applied = Some(wanted),
            Err(err) => crate::log_error!("start with Windows: {err:#}"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_names_the_user_and_the_exe() {
        let xml = task_xml(r"PC\Ana", r"C:\Apps\Wind & Dock\WindDock.exe");
        assert!(xml.contains(r"<UserId>PC\Ana</UserId>"));
        assert!(xml.contains(r"<Command>C:\Apps\Wind &amp; Dock\WindDock.exe</Command>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
    }
}
