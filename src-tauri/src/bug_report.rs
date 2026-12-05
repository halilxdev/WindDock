//! "Report a bug": the recent log lines and the system facts the settings window pre-fills a
//! GitHub issue with. Nothing is sent from here: the user reviews the report, then their
//! browser opens the issue page (see `shell::open_target`).

use std::collections::VecDeque;
use std::sync::Mutex;

use serde::Serialize;
use tauri::AppHandle;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::core::w;

use crate::start_menu::{reg_dword, reg_string};

/// How many recent log lines are kept in memory.
const LOG_CAPACITY: usize = 200;

/// The recent log lines, oldest first; nothing is written to disk.
static LOG: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Logs an error line: printed on stderr as before, and kept for the bug report.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        eprintln!("{line}");
        $crate::bug_report::push_log(line);
    }};
}

/// Keeps `line` in the ring buffer, dropping the oldest line when it is full.
pub fn push_log(line: String) {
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
