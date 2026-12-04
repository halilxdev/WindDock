//! Problems with `config.json` or the current theme, shown to the user (a warning button on
//! the dock) instead of only being written to the terminal. The last valid settings stay in
//! force while a problem lasts.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// Mirrored by `ConfigIssue` in `src/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Issue {
    /// `config` or `theme`.
    pub source: &'static str,
    /// The technical detail (not translated: it comes from the JSON parser).
    pub message: String,
}

static ISSUES: Mutex<Vec<Issue>> = Mutex::new(Vec::new());

/// Records (`Some`) or clears (`None`) the problem of `source`, and tells the windows when
/// the list changed.
pub fn report(app: &AppHandle, source: &'static str, problem: Option<String>) {
    let Ok(mut issues) = ISSUES.lock() else {
        return;
    };
    let before = issues.clone();
    issues.retain(|issue| issue.source != source);
    if let Some(message) = problem {
        issues.push(Issue { source, message });
    }
    if *issues != before {
        let _ = app.emit("config-issues", issues.clone());
    }
}

/// The frontend asks for the list when it starts (events only cover later changes).
#[tauri::command]
pub fn config_issues() -> Vec<Issue> {
    ISSUES
        .lock()
        .map(|issues| issues.clone())
        .unwrap_or_default()
}
