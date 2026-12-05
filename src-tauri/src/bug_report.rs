//! "Report a bug": the recent log lines and the system facts the settings window pre-fills a
//! GitHub issue with. Nothing is sent from here: the user reviews the report, then their
//! browser opens the issue page (see `shell::open_target`).
//!
//! The same lines are also appended, with a UTC time, to `winddock.log` in
//! `%LOCALAPPDATA%\com.winddock.app` (rotated to `winddock.old.log` past 512 KB), so that a hang
//! or a crash can be diagnosed afterwards. That file never leaves the computer.

use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::AppHandle;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::core::w;

use crate::start_menu::{reg_dword, reg_string};

/// How many recent log lines are kept in memory.
const LOG_CAPACITY: usize = 200;

/// The recent log lines, oldest first (the same lines also go to the log file).
static LOG: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
/// Size past which the log file is renamed to `winddock.old.log` and started again.
const LOG_FILE_LIMIT: u64 = 512 * 1024;

/// Logs an error line: printed on stderr as before, and kept for the bug report.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        eprintln!("{line}");
        $crate::bug_report::push_log(line);
    }};
}

/// Logs an event worth keeping that is not an error (start, exit, recovery). Same path.
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        $crate::log_error!($($arg)*);
    }};
}

/// The log file: `%LOCALAPPDATA%\com.winddock.app\winddock.log`.
pub fn log_file() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(base)
            .join("com.winddock.app")
            .join("winddock.log"),
    )
}

/// `2026-12-05 18:42:40Z` from seconds since 1970 (UTC; no time-zone lookup needed).
fn utc_stamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    // Civil date from a day count (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// Appends one line to the log file. Errors are ignored: logging must never break the app.
fn append_to_file(line: &str) {
    let Some(path) = log_file() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > LOG_FILE_LIMIT) {
        let _ = std::fs::rename(&path, path.with_file_name("winddock.old.log"));
    }
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            file,
            "{} [{}] {line}",
            utc_stamp(seconds),
            std::process::id()
        );
    }
}

/// Keeps `line` in the ring buffer, dropping the oldest line when it is full, and appends it
/// to the log file.
pub fn push_log(line: String) {
    append_to_file(&line);
    // A poisoned lock only means another thread panicked while logging: the queue is still usable.
    let mut log = LOG.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if log.len() == LOG_CAPACITY {
        log.pop_front();
    }
    log.push_back(line);
}

/// What the bug report is pre-filled with, already scrubbed of personal data.
#[derive(Serialize)]
pub struct BugReportInfo {
    pub version: String,
    pub windows: String,
    pub log: Vec<String>,
}

#[tauri::command]
pub fn bug_report_info(app: AppHandle) -> BugReportInfo {
    let scrubber = Scrubber::from_env();
    let log = LOG
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .map(|line| scrubber.scrub(line))
        .collect();
    BugReportInfo {
        version: app.package_info().version.to_string(),
        windows: windows_version(),
        log,
    }
}

/// "Windows 11 24H2 (build 26100.2605)", from the registry (read only).
fn windows_version() -> String {
    let key = w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let build = reg_string(HKEY_LOCAL_MACHINE, key, "CurrentBuild").unwrap_or_default();
    // The registry still says "Windows 10" on Windows 11: the build number tells them apart.
    let name = match build.parse::<u32>() {
        Ok(number) if number >= 22000 => "Windows 11",
        Ok(_) => "Windows 10",
        Err(_) => "Windows",
    };
    let release = reg_string(HKEY_LOCAL_MACHINE, key, "DisplayVersion").unwrap_or_default();
    let revision = reg_dword(HKEY_LOCAL_MACHINE, key, "UBR")
        .map(|ubr| format!(".{ubr}"))
        .unwrap_or_default();
    format!("{name} {release} (build {build}{revision})")
        .replace("  ", " ")
        .trim()
        .to_string()
}

/// Replaces the user's profile folder, user name and computer name with placeholders.
struct Scrubber {
    profile: Option<String>,
    user: Option<String>,
    computer: Option<String>,
}

impl Scrubber {
    fn from_env() -> Self {
        let var = |name: &str| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
        };
        Self {
            profile: var("USERPROFILE"),
            user: var("USERNAME"),
            computer: var("COMPUTERNAME"),
        }
    }

    fn scrub(&self, text: &str) -> String {
        let mut text = text.to_string();
        if let Some(profile) = &self.profile {
            text = replace_ignore_case(&text, profile, "%USERPROFILE%", false);
            text = replace_ignore_case(&text, &profile.replace('\\', "/"), "%USERPROFILE%", false);
            text = replace_ignore_case(
                &text,
                &profile.replace('\\', "\\\\"),
                "%USERPROFILE%",
                false,
            );
        }
        if let Some(user) = &self.user {
            text = replace_ignore_case(&text, user, "<user>", true);
        }
        if let Some(computer) = &self.computer {
            text = replace_ignore_case(&text, computer, "<computer>", true);
        }
        text
    }
}

/// Replaces every ASCII-case-insensitive occurrence of `needle`; with `whole_word`, only where
/// it is not glued to other letters or digits (so a short user name does not eat other words).
fn replace_ignore_case(text: &str, needle: &str, with: &str, whole_word: bool) -> String {
    if needle.is_empty() {
        return text.to_string();
    }
    let lower_text = text.to_ascii_lowercase();
    let lower_needle = needle.to_ascii_lowercase();
    let is_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut out = String::with_capacity(text.len());
    let mut rest = 0;
    let mut from = 0;
    while let Some(found) = lower_text[from..].find(&lower_needle) {
        let start = from + found;
        let end = start + lower_needle.len();
        let glued = whole_word
            && (is_word(text[..start].chars().next_back()) || is_word(text[end..].chars().next()));
        if glued {
            // Step past the first character of the match (which may be more than one byte).
            from = start + text[start..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        out.push_str(&text[rest..start]);
        out.push_str(with);
        rest = end;
        from = end;
    }
    out.push_str(&text[rest..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_utc_dates() {
        assert_eq!(utc_stamp(0), "1970-01-01 00:00:00Z");
        assert_eq!(utc_stamp(1_796_496_160), "2026-12-05 18:42:40Z");
    }

    fn scrubber() -> Scrubber {
        Scrubber {
            profile: Some(r"C:\Users\Jane".into()),
            user: Some("Jane".into()),
            computer: Some("DESK-01".into()),
        }
    }

    #[test]
    fn scrubs_profile_paths_in_every_spelling() {
        let scrubbed = scrubber()
            .scrub(r"open c:\users\jane\a.txt and C:/Users/Jane/b and C:\\Users\\Jane\\c");
        assert_eq!(
            scrubbed,
            r"open %USERPROFILE%\a.txt and %USERPROFILE%/b and %USERPROFILE%\\c"
        );
    }

    #[test]
    fn scrubs_user_and_computer_names_as_whole_words() {
        let scrubbed = scrubber().scrub("jane on desk-01, not janet");
        assert_eq!(scrubbed, "<user> on <computer>, not janet");
    }

    #[test]
    fn keeps_text_without_personal_data() {
        assert_eq!(
            scrubber().scrub("cannot list windows"),
            "cannot list windows"
        );
    }
}
