//! Look and language chosen by the user: `language` and `theme` in `config.json`, and the
//! theme files in the `themes` folder next to it.
//!
//! A theme is a JSON file `themes/<name>.json`:
//! `{ "variables": { "--bar-tint": "rgb(30 20 60)", "--bar-opacity": "0.4" } }`.
//! Its variables are CSS custom properties applied on top of the defaults of `global.css`.
//! The theme named `default` (or a missing file) changes nothing.

use std::collections::HashMap;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::Config;

/// Name of the folder of themes, inside the app config folder.
pub const THEMES_DIR: &str = "themes";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct ThemeFile {
    variables: HashMap<String, String>,
}

/// What the frontend applies. Mirrored by `UiSettings` in `src/types.ts`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UiSettings {
    /// `auto` (the language of Windows), `fr` or `en`.
    pub language: String,
    /// Name of the theme in use.
    pub theme: String,
    /// CSS custom properties of the theme (`--name` -> value).
    pub variables: HashMap<String, String>,
}

fn theme_path(app: &AppHandle, name: &str) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join(THEMES_DIR).join(format!("{name}.json")))
}

/// A theme name is a plain file name: no folder separators, no `..`.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
}

fn load_variables(app: &AppHandle, name: &str) -> Result<HashMap<String, String>> {
    if name == "default" || !is_plain_name(name) {
        return Ok(HashMap::new());
    }
    let path = theme_path(app, name)?;
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(err) => return Err(err).with_context(|| format!("cannot read the theme {name}")),
    };
    let file: ThemeFile = serde_json::from_str(&text).with_context(|| format!("invalid theme {name}"))?;
    // Only CSS custom properties: a theme cannot set anything else.
    Ok(file.variables.into_iter().filter(|(key, _)| key.starts_with("--")).collect())
}

/// The settings now in force. An invalid config or theme keeps the previous look (`None`).
pub fn current(app: &AppHandle) -> Option<UiSettings> {
    let config = Config::read(app).ok()?;
    let variables = load_variables(app, &config.theme).ok()?;
    Some(UiSettings { language: config.language, theme: config.theme, variables })
}

/// Sends the settings to every window.
pub fn broadcast(app: &AppHandle) {
    if let Some(settings) = current(app) {
        let _ = app.emit("ui-settings", settings);
    }
}

/// The frontend asks for the settings when it starts (events only cover later changes).
#[tauri::command]
pub fn ui_settings(app: AppHandle) -> UiSettings {
    current(&app).unwrap_or_else(|| UiSettings {
        language: "auto".into(),
        theme: "default".into(),
        variables: HashMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_names_are_plain_file_names() {
        assert!(is_plain_name("night-glass"));
        assert!(is_plain_name("my theme_2"));
        assert!(!is_plain_name(""));
        assert!(!is_plain_name("../secret"));
        assert!(!is_plain_name("a/b"));
        assert!(!is_plain_name("a\\b"));
    }

    #[test]
    fn a_theme_file_lists_variables() {
        let file: ThemeFile = serde_json::from_str(r#"{ "variables": { "--bar-opacity": "0.3" } }"#).expect("valid");
        assert_eq!(file.variables.get("--bar-opacity").map(String::as_str), Some("0.3"));
        let empty: ThemeFile = serde_json::from_str("{}").expect("valid");
        assert!(empty.variables.is_empty());
    }
}
