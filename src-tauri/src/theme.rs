//! Look and language chosen by the user: `language` and `theme` in `config.json`, the themes
//! shipped with the app (`src/themes`) and the user's theme files in the `themes` folder next
//! to the config.
//!
//! A theme is a JSON file `themes/<name>.json`:
//! `{ "variables": { "--bar-tint": "rgb(30 20 60)", "--bar-opacity": "0.4" } }`.
//! Its variables are CSS custom properties applied on top of the defaults of `global.css`.
//! The theme named `default` (or a missing file) changes nothing. A user file with the name of
//! a shipped theme takes its place.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::config::Config;

/// Name of the folder of themes, inside the app config folder.
pub const THEMES_DIR: &str = "themes";

/// The themes shipped with the app, in the order of the gallery (`default`, the built-in look,
/// comes first). Read-only: the user makes their own from them.
const SHIPPED: [(&str, &str); 12] = [
    ("limpid", include_str!("../../src/themes/limpid.json")),
    ("invisible", include_str!("../../src/themes/invisible.json")),
    ("chameleon", include_str!("../../src/themes/chameleon.json")),
    ("horizon", include_str!("../../src/themes/horizon.json")),
    ("crystal", include_str!("../../src/themes/crystal.json")),
    ("midnight", include_str!("../../src/themes/midnight.json")),
    ("aurora", include_str!("../../src/themes/aurora.json")),
    ("ember", include_str!("../../src/themes/ember.json")),
    ("neon", include_str!("../../src/themes/neon.json")),
    ("holo", include_str!("../../src/themes/holo.json")),
    ("brut", include_str!("../../src/themes/brut.json")),
    ("phosphor", include_str!("../../src/themes/phosphor.json")),
];

fn shipped_text(name: &str) -> Option<&'static str> {
    SHIPPED
        .iter()
        .find(|(shipped, _)| *shipped == name)
        .map(|(_, text)| *text)
}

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

/// What the backend needs from the theme. Sizes, in logical pixels: the dock window itself has
/// this height. (The corner radius is drawn by the page alone: a window region would cut the corners
/// without anti-aliasing and leave a staircase.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub height_landscape: f64,
    pub height_portrait: f64,
    /// Free room around the dock and the widgets inside their windows, for their drop shadow
    /// (`--dock-shadow-space`): the windows are this much larger on every side.
    pub shadow_space: f64,
    /// A light theme (`--color-scheme: light`): the blur behind the Start screen is tinted light.
    pub light: bool,
}

impl Default for Look {
    /// The values of `global.css`.
    fn default() -> Self {
        Self {
            height_landscape: 72.0,
            height_portrait: 60.0,
            shadow_space: 16.0,
            light: false,
        }
    }
}

static LOOK: Mutex<Look> = Mutex::new(Look {
    height_landscape: 72.0,
    height_portrait: 60.0,
    shadow_space: 16.0,
    light: false,
});

/// What the current theme tells the backend.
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
        light: scheme(variables) == tauri::Theme::Light,
    }
}

/// `default`, the shipped themes, then the user's own (files `<name>.json` with a plain name in
/// the `themes` folder).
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
                && shipped_text(name).is_none()
            {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    std::iter::once("default")
        .chain(SHIPPED.iter().map(|(name, _)| *name))
        .map(String::from)
        .chain(names)
        .collect()
}

/// The shipped themes that no file of the user replaces: they cannot be edited or exported.
pub fn read_only(app: &AppHandle) -> Vec<String> {
    SHIPPED
        .iter()
        .filter(|(name, _)| !theme_path(app, name).is_ok_and(|path| path.is_file()))
        .map(|(name, _)| name.to_string())
        .collect()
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
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => match shipped_text(name) {
            Some(text) => text.to_string(),
            None => return Ok(HashMap::new()),
        },
        Err(err) => return Err(err).with_context(|| format!("cannot read the theme {name}")),
    };
    parse_theme(name, &text)
}

fn parse_theme(name: &str, text: &str) -> Result<HashMap<String, String>> {
    let file: ThemeFile =
        serde_json::from_str(text).with_context(|| format!("invalid theme {name}"))?;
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

/// Switches to a theme at once (the welcome screen; the settings save their whole page).
#[tauri::command]
pub fn choose_theme(app: AppHandle, name: String) -> Result<(), String> {
    let choose = || -> Result<()> {
        anyhow::ensure!(list(&app).contains(&name), "unknown theme");
        let mut config = Config::read(&app)?;
        config.theme.clone_from(&name);
        config.write(&app)?;
        // An open settings window saves its whole page: it must not bring the old theme back.
        let _ = app.emit_to(crate::settings::LABEL, "theme-chosen", &name);
        Ok(())
    };
    choose().map_err(|err| format!("{err:#}"))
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
    pick_name(wanted, &list(app))
}

/// `wanted` made into a plain name that none of `taken` has. Compared without case, as Windows
/// compares file names: `Midnight.json` would replace the shipped `midnight`.
fn pick_name(wanted: &str, taken: &[String]) -> String {
    let is_taken = |name: &str| {
        let lower = name.to_lowercase();
        lower == "default" || taken.iter().any(|other| other.to_lowercase() == lower)
    };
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
    let base: String = match cleaned.trim() {
        "" => "imported".to_string(),
        name if name.eq_ignore_ascii_case("default") => "imported".to_string(),
        name => name.chars().take(40).collect(),
    };
    let mut name = base.clone();
    let mut number = 2;
    while is_taken(&name) {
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

/// `--color-scheme: light` makes a light title bar, anything else a dark one.
fn scheme(variables: &HashMap<String, String>) -> tauri::Theme {
    match variables.get("--color-scheme").map(|value| value.trim()) {
        Some("light") => tauri::Theme::Light,
        _ => tauri::Theme::Dark,
    }
}

/// The title bar that goes with the theme in use.
pub fn title_bar(app: &AppHandle) -> tauri::Theme {
    current(app).map_or(tauri::Theme::Dark, |settings| scheme(&settings.variables))
}

/// Takes the settings into account: the backend keeps the sizes it needs, then every window
/// gets the settings. Call this before placing the bars again.
pub fn broadcast(app: &AppHandle) {
    if let Some(settings) = current(app) {
        if let Ok(mut look) = LOOK.lock() {
            *look = look_from(&settings.variables);
        }
        // The title bars of the windows that have one follow the look.
        for label in [crate::settings::LABEL, crate::welcome::LABEL] {
            if let Some(window) = app.get_webview_window(label) {
                let _ = window.set_theme(Some(scheme(&settings.variables)));
            }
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
        variables.insert("--color-scheme".to_string(), " light ".to_string());
        assert!(look_from(&variables).light);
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
    fn a_new_theme_never_replaces_another() {
        let taken: Vec<String> = ["default", "midnight", "My theme"]
            .map(String::from)
            .to_vec();
        assert_eq!(pick_name("Sunset", &taken), "Sunset");
        // Windows file names ignore case: these would overwrite the others.
        assert_eq!(pick_name("Midnight", &taken), "Midnight 2");
        assert_eq!(pick_name("my THEME", &taken), "my THEME 2");
        assert_eq!(pick_name("Default", &taken), "imported");
        assert_eq!(pick_name("a/b.c", &taken), "a-b-c");
    }

    #[test]
    fn the_shipped_themes_load_and_can_be_copied_whole() {
        for (name, text) in SHIPPED {
            assert!(is_plain_name(name), "{name}");
            let variables = parse_theme(name, text).expect(name);
            // A copy made by the user goes through these checks: nothing may be dropped.
            let safe = safe_variables(variables.clone()).expect(name);
            assert_eq!(safe.len(), variables.len(), "{name}");
        }
        assert!(shipped_text("default").is_none());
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
