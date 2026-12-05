//! "Start with Windows": the `WindDock` value of
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, set to the quoted path of the exe.
//!
//! This is the one registry value rule n° 2 of `AGENTS.md` allows from the start (see
//! `docs/DECISIONS.md`): current user only, no admin right, removed by the uninstaller. It
//! follows `start_with_windows` in `config.json` (on by default), and only in release builds,
//! so `tauri dev` never registers the development exe.

use anyhow::{Context, Result, bail};
use tauri::AppHandle;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::config::Config;

/// The `Run` key of the current user.
const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Our value in that key (the product name, as the NSIS uninstaller expects).
const VALUE_NAME: PCWSTR = w!("WindDock");

/// What to do with the `Run` value.
#[derive(Debug, PartialEq)]
enum Change {
    Write(String),
    Delete,
    Nothing,
}

/// The command line stored in the `Run` value: the exe path, quoted (it may contain spaces).
fn command_line(exe: &std::path::Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Compares what is wanted with what the registry holds, so nothing is written needlessly.
fn plan(wanted: bool, current: Option<&str>, command: &str) -> Change {
    match (wanted, current) {
        (true, Some(value)) if value.eq_ignore_ascii_case(command) => Change::Nothing,
        (true, _) => Change::Write(command.to_string()),
        (false, Some(_)) => Change::Delete,
        (false, None) => Change::Nothing,
    }
}

/// The current `Run` value, if any.
fn read_value() -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut size = (buffer.len() * size_of::<u16>()) as u32;
    // SAFETY: `buffer` and `size` are alive for the whole call and `size` is the buffer's size
    // in bytes; RRF_RT_REG_SZ makes Windows null-terminate the string it copies.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE_NAME,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

fn write_value(command: &str) -> Result<()> {
    let text = HSTRING::from(command);
    // REG_SZ data is the UTF-16 string with its terminating null.
    let bytes = ((text.len() + 1) * size_of::<u16>()) as u32;
    // SAFETY: `text` is a null-terminated UTF-16 string that lives for the whole call and
    // `bytes` is its size including the null.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE_NAME,
            REG_SZ.0,
            Some(text.as_ptr().cast()),
            bytes,
        )
    };
    if status != ERROR_SUCCESS {
        bail!("cannot write the Run value: {status:?}");
    }
    Ok(())
}

fn delete_value() -> Result<()> {
    // SAFETY: only static, null-terminated strings are passed.
    let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME) };
    if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
        bail!("cannot remove the Run value: {status:?}");
    }
    Ok(())
}

/// Whether this build touches the registry at all (release builds only).
pub fn is_active() -> bool {
    !cfg!(debug_assertions)
}

/// Makes the `Run` value follow `start_with_windows`. Called at start-up and when `config.json`
/// changes. A config that cannot be read changes nothing.
pub fn apply(app: &AppHandle) {
    if !is_active() {
        return;
    }
    let Ok(config) = Config::read(app) else {
        return;
    };
    if let Err(err) = sync(config.start_with_windows) {
        crate::log_error!("start with Windows: {err:#}");
    }
}

fn sync(wanted: bool) -> Result<()> {
    let exe = std::env::current_exe().context("cannot find the exe path")?;
    match plan(wanted, read_value().as_deref(), &command_line(&exe)) {
        Change::Write(command) => write_value(&command),
        Change::Delete => delete_value(),
        Change::Nothing => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMAND: &str = r#""C:\Apps\WindDock\WindDock.exe""#;

    #[test]
    fn quotes_the_exe_path() {
        let exe = std::path::Path::new(r"C:\Apps\Wind Dock\WindDock.exe");
        assert_eq!(command_line(exe), r#""C:\Apps\Wind Dock\WindDock.exe""#);
    }

    #[test]
    fn writes_only_when_needed() {
        assert_eq!(plan(true, None, COMMAND), Change::Write(COMMAND.into()));
        assert_eq!(plan(true, Some(COMMAND), COMMAND), Change::Nothing);
        assert_eq!(
            plan(true, Some(&COMMAND.to_lowercase()), COMMAND),
            Change::Nothing
        );
        assert_eq!(
            plan(true, Some(r#""D:\Old\WindDock.exe""#), COMMAND),
            Change::Write(COMMAND.into())
        );
        assert_eq!(plan(false, Some(COMMAND), COMMAND), Change::Delete);
        assert_eq!(plan(false, None, COMMAND), Change::Nothing);
    }
}
