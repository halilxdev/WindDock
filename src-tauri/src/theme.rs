//! Look and language chosen by the user: `language` and `theme` in `config.json`, and the
//! theme files in the `themes` folder next to it.
//!
//! A theme is a JSON file `themes/<name>.json`:
//! `{ "variables": { "--bar-tint": "rgb(30 20 60)", "--bar-opacity": "0.4" } }`.
//! Its variables are CSS custom properties applied on top of the defaults of `global.css`.
//! The theme named `default` (or a missing file) changes nothing.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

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

/// Sizes the backend needs from the theme: the dock window itself has this height. Logical
/// pixels. (The corner radius is drawn by the page alone: a window region would cut the corners
/// without anti-aliasing and leave a staircase.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub height_landscape: f64,
    pub height_portrait: f64,
    /// Free room around the dock and the widgets inside their windows, for their drop shadow
    /// (`--dock-shadow-space`): the windows are this much larger on every side.
    pub shadow_space: f64,
}

impl Default for Look {
    /// The values of `global.css`.
    fn default() -> Self {
        Self {
            height_landscape: 72.0,
            height_portrait: 60.0,
            shadow_space: 16.0,
        }
    }
}

static LOOK: Mutex<Look> = Mutex::new(Look {
    height_landscape: 72.0,
    height_portrait: 60.0,
    shadow_space: 16.0,
});

/// The sizes of the current theme.
pub fn look() -> Look {
    LOOK.lock().map(|look| *look).unwrap_or_default()
}

/// `88px` or `88` -> 88.0, kept within `min..=max` (a theme cannot make the dock unusable).
fn pixels(
    variables: &HashMap<String, String>,
    name: &str,
    default: f64,
    min: f64,
    max: f64,
) -> f64 {
    variables
        .get(name)
        .and_then(|text| {
            text.trim()
                .trim_end_matches("px")
                .trim()
                .parse::<f64>()
                .ok()
        })
        .filter(|value| value.is_finite())
        .map_or(default, |value| value.clamp(min, max))
}

fn look_from(variables: &HashMap<String, String>) -> Look {
    let default = Look::default();
    Look {
        height_landscape: pixels(
            variables,
            "--bar-height",
            default.height_landscape,
            40.0,
            200.0,
        ),
        height_portrait: pixels(
            variables,
            "--bar-height-portrait",
            default.height_portrait,
            40.0,
            200.0,
        ),
        shadow_space: pixels(
            variables,
            "--dock-shadow-space",
            default.shadow_space,
            0.0,
            20.0,
        ),
    }
}

/// `default`, then the names of the `themes` folder (files `<name>.json` with a plain name).
pub fn list(app: &AppHandle) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(dir) = app.path().app_config_dir()
        && let Ok(entries) = std::fs::read_dir(dir.join(THEMES_DIR))
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "json")
                && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
                && is_plain_name(name)
                && name != "default"
            {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    names.insert(0, "default".to_string());
    names
}

fn theme_path(app: &AppHandle, name: &str) -> Result<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()?
        .join(THEMES_DIR)
        .join(format!("{name}.json")))
}

/// A theme name is a plain file name: no folder separators, no `..`.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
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
    let file: ThemeFile =
        serde_json::from_str(&text).with_context(|| format!("invalid theme {name}"))?;
    // Only CSS custom properties: a theme cannot set anything else.
    Ok(file
        .variables
        .into_iter()
        .filter(|(key, _)| key.starts_with("--"))
        .collect())
}

/// Largest theme file accepted (an imported file is untrusted input).
const MAX_THEME_BYTES: usize = 256 * 1024;
const MAX_VARIABLES: usize = 400;
const MAX_VALUE_CHARS: usize = 200;

/// Reads an imported theme: only CSS custom properties with short plain values. A value that
/// loads something (`url(`, `@import`) is refused, since the file comes from outside.
fn parse_imported(text: &str) -> Result<HashMap<String, String>> {
    anyhow::ensure!(text.len() <= MAX_THEME_BYTES, "the theme file is too big");
    let file: ThemeFile = serde_json::from_str(text).context("not a valid theme file")?;
    safe_variables(file.variables)
}

/// Keeps the safe variables of a theme (from a file or from the editor) and checks the count.
fn safe_variables(variables: HashMap<String, String>) -> Result<HashMap<String, String>> {
    let variables: HashMap<String, String> = variables
        .into_iter()
        .filter(|(key, value)| {
            let lower = value.to_ascii_lowercase();
            key.starts_with("--")
                && value.chars().count() <= MAX_VALUE_CHARS
                && !lower.contains("url(")
                && !lower.contains("@import")
        })
        .collect();
    anyhow::ensure!(!variables.is_empty(), "the theme has no usable variable");
    anyhow::ensure!(
        variables.len() <= MAX_VARIABLES,
        "the theme has too many variables"
    );
    Ok(variables)
}

fn write_theme(app: &AppHandle, name: &str, variables: &HashMap<String, String>) -> Result<()> {
    let target = theme_path(app, name)?;
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).context("cannot create the themes folder")?;
    }
    let file = serde_json::json!({ "variables": variables });
    std::fs::write(&target, serde_json::to_string_pretty(&file)?).context("cannot save the theme")
}

/// The variables of a theme, for the editor (`default` has none: it is the built-in look).
#[tauri::command]
pub fn theme_variables(app: AppHandle, name: String) -> Result<HashMap<String, String>, String> {
    load_variables(&app, &name).map_err(|err| format!("{err:#}"))
}

/// Creates a theme from the editor. The name is made free (`My theme 2` if taken); returns the
/// name it got.
#[tauri::command]
pub fn create_theme(
    app: AppHandle,
    name: String,
    variables: HashMap<String, String>,
) -> Result<String, String> {
    let create = || -> Result<String> {
        let variables = safe_variables(variables)?;
        let name = free_name(&app, &name);
        write_theme(&app, &name, &variables)?;
        Ok(name)
    };
    create().map_err(|err| format!("{err:#}"))
}

/// Saves the editor's variables into an existing theme of the user (never `default`).
#[tauri::command]
pub fn save_theme(
    app: AppHandle,
    name: String,
    variables: HashMap<String, String>,
) -> Result<(), String> {
    let save = || -> Result<()> {
        anyhow::ensure!(
            name != "default" && is_plain_name(&name),
            "this theme cannot be edited"
        );
        anyhow::ensure!(
            theme_path(&app, &name)?.is_file(),
            "the theme does not exist"
        );
        write_theme(&app, &name, &safe_variables(variables)?)
    };
    save().map_err(|err| format!("{err:#}"))
}

/// Deletes a theme of the user (never `default`). A config that still names it falls back to
/// the built-in look.
#[tauri::command]
pub fn delete_theme(app: AppHandle, name: String) -> Result<(), String> {
    if name == "default" || !is_plain_name(&name) {
        return Err("this theme cannot be deleted".into());
    }
    let path = theme_path(&app, &name).map_err(|err| format!("{err:#}"))?;
    std::fs::remove_file(path).map_err(|err| format!("cannot delete the theme: {err}"))
}

/// A free theme name built from a file name: plain characters only, never `default`, never
/// the name of an existing theme.
fn free_name(app: &AppHandle, wanted: &str) -> String {
    let cleaned: String = wanted
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | ' ') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let base = match cleaned.trim() {
        "" | "default" => "imported".to_string(),
        name => name.chars().take(40).collect(),
    };
    let taken = list(app);
    let mut name = base.clone();
    let mut number = 2;
    while taken.contains(&name) || name == "default" {
        name = format!("{base} {number}");
        number += 1;
    }
    name
}

/// Asks for a theme file, checks it and adds it to the `themes` folder. Returns the name it
/// got, or `None` when the user cancelled the dialog.
#[tauri::command]
pub async fn import_theme(
    app: AppHandle,
    window: WebviewWindow,
    title: String,
    filter_label: String,
) -> Result<Option<String>, String> {
    let owner = window.hwnd().map_err(|err| err.to_string())?;
    let Some(path) = crate::file_dialog::pick_open(owner, &title, &filter_label) else {
        return Ok(None);
    };
    let import = || -> Result<String> {
        let text = std::fs::read_to_string(&path).context("cannot read the file")?;
        let variables = parse_imported(&text)?;
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("imported");
        let name = free_name(&app, stem);
        write_theme(&app, &name, &variables)?;
        Ok(name)
    };
    import().map(Some).map_err(|err| format!("{err:#}"))
}

/// Asks where to save a copy of the theme `name`. Returns false when the user cancelled.
#[tauri::command]
pub async fn export_theme(
    app: AppHandle,
    window: WebviewWindow,
    name: String,
    title: String,
    filter_label: String,
) -> Result<bool, String> {
    if name == "default" || !is_plain_name(&name) {
        return Err("this theme cannot be exported".into());
    }
    let source = theme_path(&app, &name).map_err(|err| format!("{err:#}"))?;
    if !source.is_file() {
        return Err("the theme file does not exist".into());
    }
    let owner = window.hwnd().map_err(|err| err.to_string())?;
    let Some(target) =
        crate::file_dialog::pick_save(owner, &title, &filter_label, &format!("{name}.json"))
    else {
        return Ok(false);
    };
    std::fs::copy(&source, &target).map_err(|err| format!("cannot save the file: {err}"))?;
    Ok(true)
}

/// The settings now in force. An invalid config or theme keeps the previous look (`None`).
pub fn current(app: &AppHandle) -> Option<UiSettings> {
    let config = Config::read(app).ok()?;
    let variables = match load_variables(app, &config.theme) {
        Ok(variables) => {
            crate::config_issues::report(app, "theme", None);
            variables
        }
        Err(err) => {
            crate::log_error!("{err:#}: keeping the previous theme");
            crate::config_issues::report(app, "theme", Some(format!("{err:#}")));
            return None;
        }
    };
    Some(UiSettings {
        language: config.language,
        theme: config.theme,
        variables,
    })
}

/// Takes the settings into account: the backend keeps the sizes it needs, then every window
/// gets the settings. Call this before placing the bars again.
pub fn broadcast(app: &AppHandle) {
    if let Some(settings) = current(app) {
        if let Ok(mut look) = LOOK.lock() {
            *look = look_from(&settings.variables);
        }
        let _ = app.emit("ui-settings", settings);
    }
}

/// Reads the sizes of the theme without telling the windows (start-up, before they exist).
pub fn load_look(app: &AppHandle) {
    if let Some(settings) = current(app)
        && let Ok(mut look) = LOOK.lock()
    {
        *look = look_from(&settings.variables);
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
    fn the_look_comes_from_the_theme_within_limits() {
        let mut variables = HashMap::new();
        assert_eq!(look_from(&variables), Look::default());
        variables.insert("--bar-height".to_string(), "96px".to_string());
        variables.insert("--bar-height-portrait".to_string(), "5px".to_string());
        let look = look_from(&variables);
        assert_eq!(look.height_landscape, 96.0);
        assert_eq!(
            look.height_portrait, 40.0,
            "too small: raised to the minimum"
        );
        variables.insert("--bar-height".to_string(), "oops".to_string());
        assert_eq!(
            look_from(&variables).height_landscape,
            Look::default().height_landscape,
            "not a number: the default"
        );
    }

    #[test]
    fn an_imported_theme_keeps_only_safe_variables() {
        let text = r##"{ "variables": { "--bar-tint": "rgb(1 2 3)", "color": "red",
            "--logo": "URL(https://example.com/a.png)", "--ok": "0.4" } }"##;
        let variables = parse_imported(text).expect("valid");
        let mut keys: Vec<_> = variables.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["--bar-tint", "--ok"]);
        assert!(parse_imported("{}").is_err(), "no variable");
        assert!(parse_imported("not json").is_err());
        assert!(
            parse_imported(&" ".repeat(MAX_THEME_BYTES + 1)).is_err(),
            "too big"
        );
    }

    #[test]
    fn the_editor_variables_are_checked_like_imported_ones() {
        let mut variables = HashMap::new();
        variables.insert("--bar-radius".to_string(), "30px".to_string());
        variables.insert(
            "--bar-tint".to_string(),
            "url(https://example.com/x)".to_string(),
        );
        variables.insert("color".to_string(), "red".to_string());
        let safe = safe_variables(variables).expect("one variable is safe");
        assert_eq!(safe.len(), 1);
        assert!(safe.contains_key("--bar-radius"));
        assert!(safe_variables(HashMap::new()).is_err(), "nothing to save");
    }

    #[test]
    fn a_theme_file_lists_variables() {
        let file: ThemeFile =
            serde_json::from_str(r#"{ "variables": { "--bar-opacity": "0.3" } }"#).expect("valid");
        assert_eq!(
            file.variables.get("--bar-opacity").map(String::as_str),
            Some("0.3")
        );
        let empty: ThemeFile = serde_json::from_str("{}").expect("valid");
        assert!(empty.variables.is_empty());
    }
}
