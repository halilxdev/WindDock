//! User configuration (`config.json` in the app config folder).
//!
//! Everything about a bar is per monitor: whether it exists and what it shows.

use std::collections::{BTreeMap, HashMap};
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
    /// The Start button.
    Start,
    /// The apps: pinned and running.
    Windows,
    /// Bluetooth battery rings above the Wi-Fi, Bluetooth and volume buttons.
    System,
    /// The media player: what plays now (cover, title, artist) and previous / play / next.
    Media,
    /// The time and date.
    Clock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarPosition {
    #[default]
    Bottom,
}

/// Which windows a bar lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowsScope {
    /// Every open window, whatever its monitor.
    #[default]
    All,
    /// Only the windows currently on this bar's monitor.
    Monitor,
}

/// An app pinned to a bar. Launched through its executable, or through its AppUserModelID
/// for Store apps (which have no usable executable).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PinnedApp {
    pub aumid: String,
    pub exe: String,
    pub name: String,
}

/// A place on Earth, chosen by the user (searched by name, never guessed from the device).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    /// What the user sees, e.g. "Lyon, France".
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// Where a widget sits: stuck to a side of the dock (it follows the dock as it grows, shrinks
/// or moves), or at a free place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetAnchor {
    /// Just right of the dock (the default).
    #[default]
    Right,
    /// Just left of the dock.
    Left,
    /// At `x`, wherever the dock is.
    Free,
}

/// Which edge of a landscape monitor the sidebar takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarSide {
    /// The outer edge: right, unless another monitor touches it there.
    #[default]
    Auto,
    Left,
    Right,
}

/// A thin column at the side of a landscape monitor holding its widgets, instead of the dock
/// line. Ignored on a portrait monitor (too narrow): the widgets go back beside the dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarConfig {
    pub enabled: bool,
    pub side: SidebarSide,
}

/// The weather widget of one monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherWidget {
    pub enabled: bool,
    /// `None` until the user picks a city: the widget then asks for one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
    /// Stuck to the dock or free, set by dragging the widget.
    pub anchor: WidgetAnchor,
    /// Left edge of a free widget, in logical pixels from the left of its monitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
}

impl Default for WeatherWidget {
    fn default() -> Self {
        Self {
            enabled: true,
            place: None,
            anchor: WidgetAnchor::Right,
            x: None,
        }
    }
}

/// The focus timer widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimerWidget {
    pub enabled: bool,
    /// Length of a focus session, in minutes.
    pub minutes: u16,
    /// A soft chime when it ends.
    pub sound: bool,
}

impl Default for TimerWidget {
    fn default() -> Self {
        Self {
            enabled: false,
            minutes: 25,
            sound: true,
        }
    }
}

/// A widget a monitor can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetKind {
    Weather,
    /// Processor and memory use.
    System,
    /// Charge of the computer and its Bluetooth devices.
    Batteries,
    /// Focus timer.
    Timer,
    /// A name written by a later version: ignored rather than making the file invalid.
    #[serde(other)]
    Unknown,
}

impl WidgetKind {
    pub const ALL: [WidgetKind; 4] = [Self::Weather, Self::System, Self::Batteries, Self::Timer];
}

/// Where one widget dock sits on the line of its monitor's dock.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetPlace {
    pub anchor: WidgetAnchor,
    /// Left edge of a free dock, in logical pixels from the left of its monitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    /// Among the docks stuck to the same side, how far from the dock (0 = right next to it).
    #[serde(skip_serializing_if = "is_zero")]
    pub rank: u32,
}

fn is_zero(rank: &u32) -> bool {
    *rank == 0
}

/// The widgets of one monitor. They sit on the line of its dock: all in one small dock (the
/// default), or each in its own. Files written before widgets could be ordered or moved to
/// another monitor have no `shown`: their switches (`weather.enabled`, `system`...) decide, on
/// the main monitor only, and the group's place is under `weather`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetsConfig {
    pub weather: WeatherWidget,
    /// Processor and memory use.
    pub system: bool,
    /// Charge of the computer and its Bluetooth devices.
    pub batteries: bool,
    pub timer: TimerWidget,
    /// The widgets shown on this monitor, in order (see above when missing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<Vec<WidgetKind>>,
    /// One dock for all the widgets of the monitor, or one dock each.
    pub grouped: bool,
    /// Place of the group's dock; missing: `weather.anchor` and `weather.x`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<WidgetPlace>,
    /// Places of the separate docks.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub places: BTreeMap<WidgetKind, WidgetPlace>,
    /// What the widget System shows, in order; missing: the processor and the memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_meters: Option<Vec<SystemMeter>>,
    /// The drive whose space the widget System shows (`D:`); missing: the one of Windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_disk: Option<String>,
    /// The widgets in a column at the side of the monitor (landscape only).
    pub sidebar: SidebarConfig,
}

/// A figure the widget System can show. Mirrored by `SystemMeter` in `src/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemMeter {
    Processor,
    Memory,
    /// The busiest graphics card, as the Task Manager counts it.
    Gpu,
    /// Space used on a drive.
    Disk,
    /// What comes in from the network, against the speed of the link.
    Network,
    /// A name this version does not know (a typo, or a later version's): ignored.
    #[serde(other)]
    Unknown,
}

impl SystemMeter {
    /// The most a widget shows: beyond, it would push the dock too far.
    pub const MOST: usize = 4;
}

/// A drive name as `D:`, from what the user or the page gave; `None` if it is not one.
pub fn drive_name(text: &str) -> Option<String> {
    let mut chars = text.trim().chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    let rest: String = chars.collect();
    matches!(rest.as_str(), "" | ":" | ":\\" | ":/")
        .then(|| format!("{}:", letter.to_ascii_uppercase()))
}

impl Default for WidgetsConfig {
    fn default() -> Self {
        Self {
            weather: WeatherWidget::default(),
            system: false,
            batteries: false,
            timer: TimerWidget::default(),
            shown: None,
            grouped: true,
            group: None,
            places: BTreeMap::new(),
            system_meters: None,
            system_disk: None,
            sidebar: SidebarConfig::default(),
        }
    }
}

impl WidgetsConfig {
    /// Whether the widgets of a monitor standing `orientation` go in its sidebar.
    pub fn in_sidebar(&self, orientation: Orientation) -> bool {
        self.sidebar.enabled && orientation == Orientation::Landscape
    }

    /// What the widget System shows, in order, each once, those known only, at most `MOST`.
    pub fn meters(&self) -> Vec<SystemMeter> {
        let Some(listed) = &self.system_meters else {
            return vec![SystemMeter::Processor, SystemMeter::Memory];
        };
        let mut meters: Vec<SystemMeter> = Vec::new();
        for meter in listed {
            if *meter != SystemMeter::Unknown && !meters.contains(meter) {
                meters.push(*meter);
            }
        }
        meters.truncate(SystemMeter::MOST);
        meters
    }

    /// The drive of the widget System, `None` for the one of Windows.
    pub fn disk(&self) -> Option<String> {
        self.system_disk.as_deref().and_then(drive_name)
    }

    /// The widgets this monitor shows, in order, each once. `primary`: whether it is the main
    /// monitor, the only one with widgets in older files.
    pub fn kinds(&self, primary: bool) -> Vec<WidgetKind> {
        let listed = match &self.shown {
            Some(shown) => shown.clone(),
            None if primary => WidgetKind::ALL
                .into_iter()
                .filter(|kind| match kind {
                    WidgetKind::Weather => self.weather.enabled,
                    WidgetKind::System => self.system,
                    WidgetKind::Batteries => self.batteries,
                    WidgetKind::Timer => self.timer.enabled,
                    WidgetKind::Unknown => false,
                })
                .collect(),
            None => Vec::new(),
        };
        let mut kinds: Vec<WidgetKind> = Vec::new();
        for kind in listed {
            if kind != WidgetKind::Unknown && !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        kinds
    }

    /// Shows exactly `kinds`, in that order. The switches of older files are kept in step, so
    /// that an older version still finds the same widgets.
    pub fn set_kinds(&mut self, kinds: &[WidgetKind]) {
        let mut shown: Vec<WidgetKind> = Vec::new();
        for kind in kinds {
            if *kind != WidgetKind::Unknown && !shown.contains(kind) {
                shown.push(*kind);
            }
        }
        self.weather.enabled = shown.contains(&WidgetKind::Weather);
        self.system = shown.contains(&WidgetKind::System);
        self.batteries = shown.contains(&WidgetKind::Batteries);
        self.timer.enabled = shown.contains(&WidgetKind::Timer);
        self.places.retain(|kind, _| shown.contains(kind));
        self.shown = Some(shown);
    }

    /// Where the group's dock sits.
    pub fn group_place(&self) -> WidgetPlace {
        self.group.unwrap_or(WidgetPlace {
            anchor: self.weather.anchor,
            x: self.weather.x,
            rank: 0,
        })
    }

    /// Where the separate dock of `kind` sits: remembered, or stuck right of the dock after
    /// the others, in the order of the widgets.
    pub fn place_of(&self, kind: WidgetKind, primary: bool) -> WidgetPlace {
        self.places.get(&kind).copied().unwrap_or_else(|| {
            let index = self
                .kinds(primary)
                .iter()
                .position(|other| *other == kind)
                .unwrap_or(0);
            WidgetPlace {
                anchor: WidgetAnchor::Right,
                x: None,
                // After every remembered place.
                rank: 1000 + index as u32,
            }
        })
    }
}

/// Default number of apps shown before the "more" button.
const DEFAULT_MAX_APPS: usize = 8;

/// Settings of one monitor's bar. Missing fields fall back to defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MonitorConfig {
    pub enabled: bool,
    pub position: BarPosition,
    pub windows_scope: WindowsScope,
    /// `None` = use the defaults for the monitor orientation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elements: Option<Vec<BarElement>>,
    /// Apps pinned, in order. Shared by every dock: only the main monitor's entry is used.
    pub pinned: Vec<PinnedApp>,
    /// Order of the apps (pinned and running), as app keys; apps not listed come last. Shared
    /// like `pinned`.
    pub app_order: Vec<String>,
    /// How many apps the bar shows before the "more" button.
    pub max_apps: usize,
    /// The bar copies the elements, windows scope and app count of the main monitor's bar.
    /// `None` = decided by the file: a monitor with its own `elements` keeps them, any other
    /// follows the main monitor. Never applies to the main monitor itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_as_primary: Option<bool>,
    /// "Hidden dock": the bar reserves no space and only appears while the mouse touches the
    /// bottom edge of its monitor. A bar that follows the main monitor copies this too.
    pub auto_hide: bool,
    /// The colours of the album cover light the glass around the media player while it plays.
    /// A bar that follows the main monitor copies this too.
    pub media_glow: bool,
    /// Where the dock sits horizontally: offset in logical pixels from the centred place
    /// (positive = right), set by dragging it. `0` = centred, which is the default.
    #[serde(skip_serializing_if = "offset_is_centred")]
    pub dock_offset: f64,
    /// Widgets of this monitor, on the line of its dock. Never copied from the main monitor.
    pub widgets: WidgetsConfig,
}

/// Keeps `dock_offset` out of the file while the dock is centred (the usual case).
fn offset_is_centred(offset: &f64) -> bool {
    offset.abs() < 0.5
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: BarPosition::default(),
            windows_scope: WindowsScope::default(),
            elements: None,
            pinned: Vec::new(),
            app_order: Vec::new(),
            max_apps: DEFAULT_MAX_APPS,
            same_as_primary: None,
            auto_hide: false,
            media_glow: true,
            dock_offset: 0.0,
            widgets: WidgetsConfig::default(),
        }
    }
}

impl MonitorConfig {
    /// Whether this bar follows the main monitor's bar (see `same_as_primary`).
    pub fn mirrors_primary(&self) -> bool {
        self.same_as_primary.unwrap_or(self.elements.is_none())
    }

    /// Elements to display: the user's choice, otherwise the defaults for the orientation.
    /// The user trims or extends the list per monitor in `config.json`.
    pub fn elements_or_default(&self, orientation: Orientation) -> Vec<BarElement> {
        self.elements.clone().unwrap_or_else(|| match orientation {
            Orientation::Landscape | Orientation::Portrait => {
                vec![
                    BarElement::Start,
                    BarElement::Windows,
                    BarElement::Media,
                    BarElement::System,
                    BarElement::Clock,
                ]
            }
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub monitors: HashMap<String, MonitorConfig>,
    /// Hide the native Windows taskbar, which WinDock replaces (on by default).
    pub hide_native_taskbar: bool,
    /// `auto` (the language of Windows), `fr` or `en`.
    pub language: String,
    /// Name of a theme of the `themes` folder (`default` = the built-in look).
    pub theme: String,
    /// Start WindDock when the user signs in to Windows (on by default; see `autostart.rs`).
    pub start_with_windows: bool,
    /// The welcome window of the first start has been shown (see `welcome.rs`).
    pub welcome_shown: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            monitors: HashMap::new(),
            hide_native_taskbar: true,
            language: "auto".into(),
            theme: "default".into(),
            start_with_windows: true,
            welcome_shown: false,
        }
    }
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
            Ok(text) => serde_json::from_str(&text).with_context(|| format!("invalid {FILE_NAME}")),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err).with_context(|| format!("cannot read {FILE_NAME}")),
        }
    }

    /// Writes `config.json` (through a temporary file, so a reader never sees half of it).
    /// Fields this version does not know are not kept.
    pub fn write(&self, app: &AppHandle) -> Result<()> {
        let path = Self::path(app)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).context("cannot create the config folder")?;
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_string_pretty(self)?)
            .with_context(|| format!("cannot write {FILE_NAME}"))?;
        std::fs::rename(&temp, &path).with_context(|| format!("cannot replace {FILE_NAME}"))?;
        Ok(())
    }

    pub fn monitor(&self, id: &str) -> MonitorConfig {
        self.monitors.get(id).cloned().unwrap_or_default()
    }

    /// The settings a monitor's bar really uses: its own, except that a bar which follows the
    /// main monitor takes that monitor's elements, windows scope and app count.
    pub fn monitor_for(&self, id: &str, primary_id: &str) -> MonitorConfig {
        let mut settings = self.monitor(id);
        // The pinned apps and their order are the same on every dock: the main monitor's.
        if id != primary_id {
            let primary = self.monitor(primary_id);
            settings.pinned = primary.pinned;
            settings.app_order = primary.app_order;
        }
        if id != primary_id && settings.mirrors_primary() {
            let primary = self.monitor(primary_id);
            settings.elements = primary.elements;
            settings.windows_scope = primary.windows_scope;
            settings.max_apps = primary.max_apps;
            settings.auto_hide = primary.auto_hide;
            settings.media_glow = primary.media_glow;
        }
        settings
    }

    /// Calls `on_change` whenever `config.json` or a file of the `themes` folder is created,
    /// modified, replaced or deleted.
    /// The returned watcher must be kept alive. Editors often save through a temporary file
    /// and a rename, so the folder is watched rather than the file itself.
    pub fn watch(
        app: &AppHandle,
        on_change: impl Fn() + Send + 'static,
    ) -> Result<RecommendedWatcher> {
        let dir = Self::path(app)?
            .parent()
            .map(PathBuf::from)
            .context("config path has no parent folder")?;
        std::fs::create_dir_all(&dir).context("cannot create the config folder")?;

        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if let Ok(event) = event
                    && event.paths.iter().any(|path| {
                        path.file_name() == Some(OsStr::new(FILE_NAME))
                            || path.components().any(|part| {
                                part.as_os_str() == OsStr::new(crate::theme::THEMES_DIR)
                            })
                    })
                {
                    on_change();
                }
            })?;
        watcher.watch(&dir, RecursiveMode::Recursive)?;
        Ok(watcher)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_meters_are_cleaned_up() {
        let widgets: WidgetsConfig = serde_json::from_str(
            r#"{ "system_meters": ["gpu", "temperature", "gpu", "disk", "processor", "memory", "network"] }"#,
        )
        .expect("valid widgets");
        // The unknown one and the double are dropped, and four at most are kept.
        assert_eq!(
            widgets.meters(),
            [
                SystemMeter::Gpu,
                SystemMeter::Disk,
                SystemMeter::Processor,
                SystemMeter::Memory
            ]
        );
        assert_eq!(
            WidgetsConfig::default().meters(),
            [SystemMeter::Processor, SystemMeter::Memory]
        );
    }

    #[test]
    fn drive_names_are_checked() {
        assert_eq!(drive_name("d").as_deref(), Some("D:"));
        assert_eq!(drive_name(" e:\\").as_deref(), Some("E:"));
        assert_eq!(drive_name("C:/").as_deref(), Some("C:"));
        assert_eq!(drive_name("\\\\server\\share"), None);
        assert_eq!(drive_name("12"), None);
        assert_eq!(drive_name(""), None);
    }

    #[test]
    fn widgets_added_later_are_off_in_older_configs() {
        let text = r#"{ "monitors": { "display1": { "widgets": {
            "weather": { "enabled": true, "anchor": "left" } } } } }"#;
        let widgets = serde_json::from_str::<Config>(text)
            .expect("valid config")
            .monitor("display1")
            .widgets;
        assert!(widgets.weather.enabled && !widgets.system && !widgets.timer.enabled);
        assert_eq!(widgets.timer.minutes, 25);
        assert_eq!(widgets.weather.anchor, WidgetAnchor::Left);
        // Without the weather, another widget still wants the window.
        let timer_only = r#"{ "weather": { "enabled": false }, "timer": { "enabled": true } }"#;
        let timer_only = serde_json::from_str::<WidgetsConfig>(timer_only).expect("valid");
        assert_eq!(timer_only.kinds(true), [WidgetKind::Timer]);
        assert!(timer_only.grouped);
    }

    #[test]
    fn older_files_have_widgets_on_the_main_monitor_only() {
        // An older version wrote the whole entry, weather switched on, for every monitor.
        let widgets = WidgetsConfig::default();
        assert_eq!(widgets.kinds(true), [WidgetKind::Weather]);
        assert!(widgets.kinds(false).is_empty());
        // Once listed, the list decides, on any monitor, in its order and each once.
        let listed = r#"{ "shown": ["timer", "weather", "clock", "timer"] }"#;
        let listed = serde_json::from_str::<WidgetsConfig>(listed).expect("valid");
        assert_eq!(
            listed.kinds(false),
            [WidgetKind::Timer, WidgetKind::Weather]
        );
    }

    #[test]
    fn listing_widgets_keeps_the_older_switches_in_step() {
        let mut widgets = WidgetsConfig::default();
        widgets
            .places
            .insert(WidgetKind::Weather, WidgetPlace::default());
        widgets.set_kinds(&[WidgetKind::Batteries, WidgetKind::System]);
        assert!(!widgets.weather.enabled && widgets.system && widgets.batteries);
        assert!(
            widgets.places.is_empty(),
            "the place of a removed widget goes"
        );
        assert_eq!(
            widgets.kinds(false),
            [WidgetKind::Batteries, WidgetKind::System]
        );
    }

    #[test]
    fn the_group_keeps_its_older_place() {
        let text = r#"{ "weather": { "anchor": "free", "x": 300 } }"#;
        let widgets = serde_json::from_str::<WidgetsConfig>(text).expect("valid");
        assert_eq!(widgets.group_place().anchor, WidgetAnchor::Free);
        assert_eq!(widgets.group_place().x, Some(300.0));
        // A separate dock without a place goes right of the dock, after the others.
        let mut widgets = widgets;
        widgets.set_kinds(&[WidgetKind::Weather, WidgetKind::Timer]);
        assert_eq!(widgets.place_of(WidgetKind::Timer, false).rank, 1001);
    }

    #[test]
    fn pinned_apps_and_order_survive_a_round_trip() {
        let text = r#"{ "monitors": { "display1": {
            "pinned": [{ "exe": "C:/apps/a.exe", "name": "A" }],
            "app_order": ["c:/apps/a.exe"], "max_apps": 6 } } }"#;
        let config: Config = serde_json::from_str(text).expect("valid config");
        let again: Config =
            serde_json::from_str(&serde_json::to_string(&config).expect("serialises"))
                .expect("valid");
        let monitor = again.monitor("display1");
        assert_eq!(monitor.pinned.len(), 1);
        assert_eq!(monitor.pinned[0].name, "A");
        assert_eq!(monitor.app_order, vec!["c:/apps/a.exe"]);
        assert_eq!(monitor.max_apps, 6);
        assert!(monitor.enabled, "missing fields keep their defaults");
    }

    #[test]
    fn a_bar_follows_the_main_monitor_unless_it_has_its_own_elements() {
        let config: Config = serde_json::from_str(
            r#"{ "monitors": {
                "main": { "elements": ["clock"], "max_apps": 5, "windows_scope": "monitor" },
                "plain": { "enabled": true },
                "custom": { "elements": ["start"] },
                "chosen": { "elements": ["start"], "same_as_primary": true } } }"#,
        )
        .expect("valid config");
        let plain = config.monitor_for("plain", "main");
        assert_eq!(
            (plain.elements, plain.max_apps),
            (Some(vec![BarElement::Clock]), 5)
        );
        assert_eq!(plain.windows_scope, WindowsScope::Monitor);
        assert!(!plain.auto_hide);
        assert!(plain.media_glow, "on unless a monitor turns it off");
        assert_eq!(
            config.monitor_for("unknown", "main").max_apps,
            5,
            "no entry: follows"
        );
        assert_eq!(
            config.monitor_for("custom", "main").elements,
            Some(vec![BarElement::Start])
        );
        assert_eq!(
            config.monitor_for("chosen", "main").elements,
            Some(vec![BarElement::Clock])
        );
        assert_eq!(
            config.monitor_for("main", "main").max_apps,
            5,
            "the main monitor never follows"
        );
    }

    #[test]
    fn the_dock_place_is_remembered_and_stays_out_of_the_file_when_centred() {
        let text = r#"{ "monitors": { "display1": { "dock_offset": -120.5 } } }"#;
        let config: Config = serde_json::from_str(text).expect("valid config");
        let written = serde_json::to_string(&config).expect("serialises");
        let again: Config = serde_json::from_str(&written).expect("valid");
        assert_eq!(again.monitor("display1").dock_offset, -120.5);
        assert!(written.contains("dock_offset"));

        // Centred (the usual case) is the default, and is not written to the file.
        assert_eq!(Config::default().monitor("display9").dock_offset, 0.0);
        let centred = serde_json::to_string(&Config::default()).expect("serialises");
        assert!(!centred.contains("dock_offset"));
    }

    #[test]
    fn language_and_theme_have_defaults() {
        let config: Config = serde_json::from_str("{}").expect("valid config");
        assert_eq!(
            (config.language.as_str(), config.theme.as_str()),
            ("auto", "default")
        );
        let config: Config =
            serde_json::from_str(r#"{ "language": "fr", "theme": "night" }"#).expect("valid");
        assert_eq!(
            (config.language.as_str(), config.theme.as_str()),
            ("fr", "night")
        );
    }

    #[test]
    fn the_native_taskbar_is_hidden_unless_the_user_says_otherwise() {
        assert!(Config::default().hide_native_taskbar);
        let config: Config = serde_json::from_str("{}").expect("valid config");
        assert!(
            config.hide_native_taskbar,
            "a missing field keeps the default"
        );
        let config: Config =
            serde_json::from_str(r#"{ "hide_native_taskbar": false }"#).expect("valid config");
        assert!(!config.hide_native_taskbar);
    }

    #[test]
    fn an_empty_monitor_gets_the_defaults() {
        let monitor = Config::default().monitor("display9");
        assert!(monitor.enabled && monitor.pinned.is_empty() && monitor.max_apps == 8);
        let landscape = monitor.elements_or_default(Orientation::Landscape);
        assert!(landscape.contains(&BarElement::System) && landscape.contains(&BarElement::Clock));
    }
}
