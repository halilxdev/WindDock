//! Automatic updates (roadmap step 9a): WindDock *proposes* a new version, the user decides.
//!
//! Release builds look at the latest GitHub release (`latest.json`) a short while after
//! start-up, then every few hours. While a newer version waits, the dock shows a discreet
//! button; nothing is downloaded before the user clicks "Install and restart". The official
//! updater plugin then downloads the NSIS installer, refuses it unless its signature matches the
//! public key of `tauri.conf.json`, gives the native taskbar back and runs the installer
//! (passive mode), which starts WindDock again.
//!
//! Until the maintainer puts the real public key in `tauri.conf.json`, the key is a placeholder
//! and every check is skipped quietly (see `docs/RELEASE.md`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use anyhow::Result;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{bars, native_taskbar};

/// First automatic check, once the bars are up and the network is likely ready.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(60);
/// Then one check every few hours.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
/// Text of the public key placeholder in `tauri.conf.json`: no checks while it is there.
const PUBKEY_PLACEHOLDER: &str = "WINDDOCK_UPDATER_PUBKEY_PLACEHOLDER";
/// The download progress is sent at most once per this many bytes.
const PROGRESS_STEP: u64 = 256 * 1024;

/// A newer version found on GitHub. Mirrored by `UpdateInfo` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    /// The release notes (GitHub release text), shown as plain text.
    pub notes: Option<String>,
    /// Publication date, milliseconds since 1970 (formatted by the frontend).
    pub date_ms: Option<i64>,
}

/// What the dock and the settings show. Mirrored by `UpdateStatus` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    /// False while the public key is still the placeholder: updates are off.
    pub configured: bool,
    pub available: Option<UpdateInfo>,
    pub installing: bool,
}

/// Download progress. Mirrored by `UpdateProgress` in `src/types.ts`.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgress {
    pub downloaded: u64,
    pub total: Option<u64>,
}

/// The update waiting for the user's consent (kept to install exactly what was shown).
static PENDING: Mutex<Option<Update>> = Mutex::new(None);
static INSTALLING: AtomicBool = AtomicBool::new(false);

/// True when `tauri.conf.json` holds a real public key (not the placeholder).
fn configured(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater.get("pubkey"))
        .and_then(|key| key.as_str())
        .is_some_and(is_real_key)
}

fn is_real_key(key: &str) -> bool {
    !key.trim().is_empty() && !key.contains(PUBKEY_PLACEHOLDER)
}

fn info_of(update: &Update) -> UpdateInfo {
    UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone().filter(|notes| !notes.trim().is_empty()),
        date_ms: update.date.map(|date| date.unix_timestamp() * 1000),
    }
}

fn status(app: &AppHandle) -> UpdateStatus {
    let available = PENDING
        .lock()
        .ok()
        .and_then(|pending| pending.as_ref().map(info_of));
    UpdateStatus {
        current_version: app.package_info().version.to_string(),
        configured: configured(app),
        available,
        installing: INSTALLING.load(Ordering::SeqCst),
    }
}

fn broadcast(app: &AppHandle) {
    let _ = app.emit("update-status", status(app));
}

/// Gives the screen back as on a normal exit: the installer ends the process with
/// `std::process::exit`, which skips `RunEvent::ExitRequested` in `lib.rs`.
fn before_exit(app: AppHandle) -> impl Fn() + Send + Sync + 'static {
    move || {
        native_taskbar::restore();
        // The AppBars belong to the bar windows: release them on the main thread, and wait
        // (briefly) for it, since the process ends right after this hook.
        let (done, wait) = mpsc::channel();
        let handle = app.clone();
        let queued = app.run_on_main_thread(move || {
            bars::unregister_all(&handle);
            let _ = done.send(());
        });
        if queued.is_ok() {
            let _ = wait.recv_timeout(Duration::from_secs(2));
        }
    }
}

/// Asks GitHub for a newer version and remembers it (or forgets the old one).
async fn check(app: &AppHandle) -> Result<()> {
    let updater = app
        .updater_builder()
        .on_before_exit(before_exit(app.clone()))
        .build()?;
    let found = updater.check().await?;
    if let Ok(mut pending) = PENDING.lock() {
        *pending = found;
    }
    broadcast(app);
    Ok(())
}

/// Starts the automatic checks: release builds only, and only once the public key is set.
pub fn start(app: &AppHandle) {
    if cfg!(debug_assertions) || !configured(app) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_CHECK_DELAY);
        loop {
            if !INSTALLING.load(Ordering::SeqCst)
                && let Err(err) = tauri::async_runtime::block_on(check(&app))
            {
                // Offline, or no release published yet: try again at the next round.
                crate::log_error!("update check failed: {err:#}");
            }
            std::thread::sleep(CHECK_INTERVAL);
        }
    });
}

/// The current state, asked by a window when it starts (events cover later changes).
#[tauri::command]
pub fn update_status(app: AppHandle) -> UpdateStatus {
    status(&app)
}

/// "Check for updates" in the settings (works in dev builds too, to test the flow).
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<UpdateStatus, String> {
    if configured(&app) && !INSTALLING.load(Ordering::SeqCst) {
        check(&app).await.map_err(|err| format!("{err:#}"))?;
    }
    Ok(status(&app))
}

/// "Install and restart": downloads, verifies the signature, then runs the installer and
/// quits (the installer starts WindDock again). Only ever called by a click of the user.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let update = PENDING
        .lock()
        .ok()
        .and_then(|pending| pending.clone())
        .ok_or_else(|| "no update to install".to_string())?;
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("an update is already being installed".to_string());
    }
    broadcast(&app);
    let result = download_and_install(&app, &update).await;
    // Still here: the download or the installer failed.
    INSTALLING.store(false, Ordering::SeqCst);
    broadcast(&app);
    result.map_err(|err| format!("{err:#}"))
}

async fn download_and_install(app: &AppHandle, update: &Update) -> Result<()> {
    let mut downloaded: u64 = 0;
    let mut reported: u64 = 0;
    let _ = app.emit(
        "update-progress",
        UpdateProgress {
            downloaded: 0,
            total: None,
        },
    );
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                if downloaded - reported >= PROGRESS_STEP || total == Some(downloaded) {
                    reported = downloaded;
                    let _ = app.emit("update-progress", UpdateProgress { downloaded, total });
                }
            },
            || {},
        )
        .await?;
    // `download` refused the file unless its signature matched. `install` runs `before_exit`,
    // starts the installer and ends the process.
    update.install(bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_and_empty_keys_turn_updates_off() {
        assert!(!is_real_key(""));
        assert!(!is_real_key("  "));
        assert!(!is_real_key(
            "WINDDOCK_UPDATER_PUBKEY_PLACEHOLDER (replace with the public key)"
        ));
        assert!(is_real_key(
            "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk="
        ));
    }

    #[test]
    fn shipped_config_still_holds_the_placeholder_or_a_key() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json"))
            .expect("valid tauri.conf.json");
        let updater = &config["plugins"]["updater"];
        assert!(updater["pubkey"].is_string());
        assert_eq!(
            updater["endpoints"][0],
            "https://github.com/halilxdev/WindDock/releases/latest/download/latest.json"
        );
        // A plain `npm run tauri build` must work without the signing key.
        assert!(config["bundle"].get("createUpdaterArtifacts").is_none());
    }
}
