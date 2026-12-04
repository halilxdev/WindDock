//! User configuration (`config.json` in the app config folder).
//!
//! Everything about a bar is per monitor: whether it exists and what it shows.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::monitors::Orientation;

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
    /// Reads `config.json`; a missing or invalid file gives the defaults
    /// (proper error reporting and hot reload come with the settings step).
    pub fn load(app: &AppHandle) -> Self {
        let Ok(dir) = app.path().app_config_dir() else {
            return Self::default();
        };
        let path = dir.join("config.json");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|err| {
            eprintln!("config.json is invalid, using defaults: {err}");
            Self::default()
        })
    }

    pub fn monitor(&self, id: &str) -> MonitorConfig {
        self.monitors.get(id).cloned().unwrap_or_default()
    }
}
