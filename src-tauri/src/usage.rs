//! How often each app is opened, for the "frequently used" apps of the Start screen. An app
//! counts as opened when it gets its first window while WindDock runs (whatever launched it).
//! Kept in `usage.json`, next to `config.json`; only app identities and counts, nothing else.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::window_tracker::WindowInfo;

const FILE_NAME: &str = "usage.json";
/// Beyond this, the least used apps are forgotten.
const MAX_ENTRIES: usize = 200;

/// Mirrored by `AppUsage` in `src/types.ts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppUsage {
    pub aumid: String,
    pub exe: String,
    /// Times the app was opened.
    pub count: u32,
    /// Last opening, in seconds since 1970.
    pub last: u64,
}

/// `None` until the file is read (on first use).
#[derive(Default)]
pub struct UsageState(Mutex<Option<HashMap<String, AppUsage>>>);

/// Same identity as `appKey` in `src/bar/apps.ts`.
fn app_key(aumid: &str, exe: &str) -> String {
    if exe.is_empty() {
        aumid.to_string()
    } else {
        exe.to_lowercase()
    }
}

fn file_path(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join(FILE_NAME))
}

fn load(app: &AppHandle) -> HashMap<String, AppUsage> {
    file_path(app)
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, usage: &HashMap<String, AppUsage>) -> Result<()> {
    let path = file_path(app)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(usage)?)?;
    Ok(())
}

/// Counts the apps that have a window in `current` but had none in `previous`.
pub fn record_new_apps(app: &AppHandle, previous: &[WindowInfo], current: &[WindowInfo]) {
    // The first look at the windows: they were already open, nobody opened them now.
    if previous.is_empty() {
        return;
    }
    let before: HashSet<String> = previous.iter().map(|w| app_key(&w.aumid, &w.exe)).collect();
    let mut opened: Vec<(String, &WindowInfo)> = Vec::new();
    for window in current {
        let key = app_key(&window.aumid, &window.exe);
        if !key.is_empty() && !before.contains(&key) && !opened.iter().any(|(k, _)| *k == key) {
            opened.push((key, window));
        }
    }
    if opened.is_empty() {
        return;
    }

    let state = app.state::<UsageState>();
    let Ok(mut guard) = state.0.lock() else {
        return;
    };
    let usage = guard.get_or_insert_with(|| load(app));
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    for (key, window) in opened {
        let entry = usage.entry(key).or_default();
        entry.aumid = window.aumid.clone();
        entry.exe = window.exe.clone();
        entry.count = entry.count.saturating_add(1);
        entry.last = now;
    }
    while usage.len() > MAX_ENTRIES {
        let Some(least) = usage
            .iter()
            .min_by_key(|(_, u)| (u.count, u.last))
            .map(|(key, _)| key.clone())
        else {
            break;
        };
        usage.remove(&least);
    }
    if let Err(err) = save(app, usage) {
        crate::log_error!("cannot save the app usage: {err:#}");
    }
}

/// The most opened apps, most used first (the most recent first on a tie).
#[tauri::command]
pub fn frequent_apps(
    app: AppHandle,
    state: tauri::State<'_, UsageState>,
    limit: usize,
) -> Vec<AppUsage> {
    let Ok(mut guard) = state.0.lock() else {
        return Vec::new();
    };
    let mut apps: Vec<AppUsage> = guard
        .get_or_insert_with(|| load(&app))
        .values()
        .cloned()
        .collect();
    apps.sort_by(|a, b| b.count.cmp(&a.count).then(b.last.cmp(&a.last)));
    apps.truncate(limit);
    apps
}
