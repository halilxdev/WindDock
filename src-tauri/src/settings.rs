//! The settings window: a normal window that edits `config.json`. It reads the whole
//! configuration, but saves only the fields it edits, merged into a fresh read of the file, so
//! it can never undo the pinned apps another window saved in the meantime.

use std::collections::HashMap;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::config::{BarElement, Config, WindowsScope};
use crate::monitors::{self, Orientation};

pub const LABEL: &str = "settings";
const SIZE: (f64, f64) = (760.0, 680.0);

/// One monitor, as the settings window shows it. Mirrored by `SettingsMonitor` in `src/types.ts`.
#[derive(Debug, Serialize)]
pub struct SettingsMonitor {
    pub id: String,
    pub orientation: Orientation,
    pub width: u32,
    pub height: u32,
    /// The main monitor (listed first): the others can follow its settings.
    pub primary: bool,
    /// This bar follows the main monitor's settings (always false for the main monitor).
    pub same_as_primary: bool,
    pub enabled: bool,
    /// Hidden dock: the bar only shows while the mouse touches the bottom edge of the monitor.
    pub auto_hide: bool,
    /// The album cover lights the glass while music plays.
    pub media_glow: bool,
    pub windows_scope: WindowsScope,
    /// What the bar shows now (the user's choice, or the defaults).
    pub elements: Vec<BarElement>,
    pub max_apps: usize,
}

/// Everything the window needs. Mirrored by `SettingsData` in `src/types.ts`.
#[derive(Debug, Serialize)]
pub struct SettingsData {
    pub language: String,
    pub theme: String,
    pub hide_native_taskbar: bool,
    /// `default` first, then the files of the `themes` folder.
    pub themes: Vec<String>,
    /// Themes shipped with the app: chosen, but neither edited nor exported.
    pub read_only_themes: Vec<String>,
    pub monitors: Vec<SettingsMonitor>,
}

/// What the window sends back. Mirrored by `SettingsPatch` in `src/types.ts`.
#[derive(Debug, Deserialize)]
pub struct SettingsPatch {
    pub language: String,
    pub theme: String,
    pub hide_native_taskbar: bool,
    pub monitors: HashMap<String, MonitorPatch>,
}

#[derive(Debug, Deserialize)]
pub struct MonitorPatch {
    pub same_as_primary: bool,
    pub enabled: bool,
    pub auto_hide: bool,
    pub media_glow: bool,
    pub windows_scope: WindowsScope,
    pub elements: Vec<BarElement>,
    pub max_apps: usize,
}

fn read(app: &AppHandle) -> Result<SettingsData> {
    let config = Config::read(app)?;
    let mut list = monitors::list(app)?;
    let primary_id = monitors::primary_id(&list).unwrap_or_default();
    // The main monitor first ("monitor 1"), the others in a stable order.
    list.sort_by(|a, b| (a.id != primary_id, &a.id).cmp(&(b.id != primary_id, &b.id)));
    let monitors = list
        .into_iter()
        .map(|monitor| {
            let settings = config.monitor_for(&monitor.id, &primary_id);
            let primary = monitor.id == primary_id;
            SettingsMonitor {
                primary,
                same_as_primary: !primary && settings.mirrors_primary(),
                orientation: monitor.orientation,
                width: monitor.width,
                height: monitor.height,
                enabled: settings.enabled,
                auto_hide: settings.auto_hide,
                media_glow: settings.media_glow,
                windows_scope: settings.windows_scope,
                elements: settings.elements_or_default(monitor.orientation),
                max_apps: settings.max_apps,
                id: monitor.id,
            }
        })
        .collect();
    Ok(SettingsData {
        language: config.language,
        theme: config.theme,
        hide_native_taskbar: config.hide_native_taskbar,
        themes: crate::theme::list(app),
        read_only_themes: crate::theme::read_only(app),
        monitors,
    })
}

/// Merges the edited fields into `config`. The elements are cleaned: no duplicates. A bar
/// that follows the main monitor keeps its own stored values untouched.
fn merge(config: &mut Config, patch: SettingsPatch, primary_id: &str) {
    config.language = patch.language;
    config.theme = patch.theme;
    config.hide_native_taskbar = patch.hide_native_taskbar;
    for (id, edited) in patch.monitors {
        let entry = config.monitors.entry(id.clone()).or_default();
        entry.enabled = edited.enabled;
        if id != primary_id {
            entry.same_as_primary = Some(edited.same_as_primary);
            if edited.same_as_primary {
                continue;
            }
        }
        entry.auto_hide = edited.auto_hide;
        entry.media_glow = edited.media_glow;
        entry.windows_scope = edited.windows_scope;
        entry.max_apps = edited.max_apps.clamp(1, 30);
        let mut elements = Vec::new();
        for element in edited.elements {
            if !elements.contains(&element) {
                elements.push(element);
            }
        }
        entry.elements = Some(elements);
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<SettingsData, String> {
    read(&app).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
pub fn save_settings(app: AppHandle, patch: SettingsPatch) -> Result<(), String> {
    let save = || -> Result<()> {
        let mut config = Config::read(&app).context("config.json is invalid: fix it first")?;
        let primary_id = monitors::list(&app)
            .ok()
            .and_then(|list| monitors::primary_id(&list))
            .unwrap_or_default();
        merge(&mut config, patch, &primary_id);
        config.write(&app)
    };
    // The file watcher applies the change (bars, theme, language, native taskbar).
    save().map_err(|err| format!("{err:#}"))
}

/// Pages of the settings window that can be opened directly (`Settings.tsx`).
const PAGES: [&str; 1] = ["widgets"];

/// Opens the settings window, or brings it to the front, on `page` if given. Async: creating a
/// window from a synchronous command can deadlock on Windows.
#[tauri::command]
pub async fn open_settings(app: AppHandle, page: Option<String>) -> Result<(), String> {
    // Only known names: they go into a script.
    let page = page.filter(|page| PAGES.contains(&page.as_str()));
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        if let Some(page) = page {
            let _ = window.emit_to(LABEL, "settings-page", page);
        }
        return Ok(());
    }
    let mut builder = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::default())
        .title("WindDock")
        .inner_size(SIZE.0, SIZE.1)
        .min_inner_size(520.0, 420.0)
        .center()
        // The title bar follows the look of the theme, not the setting of Windows.
        .theme(Some(crate::theme::title_bar(&app)));
    if let Some(page) = page {
        builder = builder.initialization_script(format!("window.__settingsPage = \"{page}\";"));
    }
    builder.build().map(|_| ()).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(elements: Vec<BarElement>, same_as_primary: bool) -> SettingsPatch {
        let monitor = MonitorPatch {
            same_as_primary,
            enabled: false,
            auto_hide: true,
            media_glow: false,
            windows_scope: WindowsScope::Monitor,
            elements,
            max_apps: 99,
        };
        SettingsPatch {
            language: "en".into(),
            theme: "night".into(),
            hide_native_taskbar: false,
            monitors: HashMap::from([("display1".to_string(), monitor)]),
        }
    }

    #[test]
    fn merging_keeps_what_the_window_does_not_edit() {
        let mut config: Config = serde_json::from_str(
            r#"{ "monitors": { "display1": { "pinned": [{ "exe": "a.exe", "name": "A" }] } } }"#,
        )
        .expect("valid config");
        merge(
            &mut config,
            patch(
                vec![BarElement::Clock, BarElement::Start, BarElement::Clock],
                false,
            ),
            "main",
        );
        let monitor = config.monitor("display1");
        assert_eq!(monitor.pinned.len(), 1, "pinned apps are not touched");
        assert!(!monitor.enabled);
        assert_eq!(monitor.max_apps, 30, "bounded");
        assert_eq!(
            monitor.elements,
            Some(vec![BarElement::Clock, BarElement::Start]),
            "no duplicates"
        );
        assert_eq!(
            (
                config.language.as_str(),
                config.theme.as_str(),
                config.hide_native_taskbar
            ),
            ("en", "night", false)
        );
        assert_eq!(monitor.same_as_primary, Some(false));
    }

    #[test]
    fn a_bar_that_follows_the_main_monitor_keeps_its_own_values() {
        let mut config: Config = serde_json::from_str(
            r#"{ "monitors": { "display1": { "elements": ["start"], "max_apps": 4 } } }"#,
        )
        .expect("valid config");
        merge(&mut config, patch(vec![BarElement::Clock], true), "main");
        let monitor = config.monitor("display1");
        assert_eq!(monitor.same_as_primary, Some(true));
        assert_eq!(
            (monitor.elements, monitor.max_apps),
            (Some(vec![BarElement::Start]), 4)
        );
        assert!(!monitor.enabled, "enabled is always saved");
    }
}
