//! User configuration (`config.json` in the app config folder).
//!
//! Everything about a bar is per monitor: whether it exists and what it shows.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::PathBuf;

use anyhow::{Context, Result};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::monitors::Orientation;

const FILE_NAME: &str = "config.json";

/// Items a bar can show. More will be added with the next steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarElement {
    Start,
    Windows,
    Clock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarPosition {
    #[default]
    Bottom,
}

/// Settings of one monitor's bar. Missing fields fall back to defaults.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct MonitorConfig {
    pub enabled: bool,
    pub position: BarPosition,
    /// `None` = use the defaults for the monitor orientation.
    pub elements: Option<Vec<BarElement>>,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: BarPosition::default(),
            elements: None,
        }
    }
}

impl MonitorConfig {
    /// Elements to display: the user's choice, otherwise a set fitting the orientation
    /// (a portrait monitor has less room, so fewer items).
    pub fn elements_or_default(&self, orientation: Orientation) -> Vec<BarElement> {
        match (&self.elements, orientation) {
            (Some(list), _) => list.clone(),
            (None, Orientation::Landscape) => {
                vec![BarElement::Start, BarElement::Windows, BarElement::Clock]
            }
            (None, Orientation::Portrait) => vec![BarElement::Start, BarElement::Clock],
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub monitors: HashMap<String, MonitorConfig>,
}

impl Config {
    fn path(app: &AppHandle) -> Result<PathBuf> {
        Ok(app.path().app_config_dir()?.join(FILE_NAME))
    }

    /// Reads `config.json`. A missing file means the defaults; an unreadable or invalid
    /// file is an error (the caller keeps the last valid config).
    pub fn read(app: &AppHandle) -> Result<Self> {
        let path = Self::path(app)?;
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .with_context(|| format!("invalid {FILE_NAME}")),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err).with_context(|| format!("cannot read {FILE_NAME}")),
        }
    }

    pub fn monitor(&self, id: &str) -> MonitorConfig {
        self.monitors.get(id).cloned().unwrap_or_default()
    }

    /// Calls `on_change` whenever `config.json` is created, modified, replaced or deleted.
    /// The returned watcher must be kept alive. Editors often save through a temporary file
    /// and a rename, so the folder is watched rather than the file itself.
    pub fn watch(app: &AppHandle, on_change: impl Fn() + Send + 'static) -> Result<RecommendedWatcher> {
        let dir = Self::path(app)?
            .parent()
            .map(PathBuf::from)
            .context("config path has no parent folder")?;
        std::fs::create_dir_all(&dir).context("cannot create the config folder")?;

        let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Ok(event) = event
                && event
                    .paths
                    .iter()
                    .any(|path| path.file_name() == Some(OsStr::new(FILE_NAME)))
            {
                on_change();
            }
        })?;
        watcher.watch(&dir, RecursiveMode::NonRecursive)?;
        Ok(watcher)
    }
}
