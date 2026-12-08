// TypeScript mirrors of the Rust structs exchanged with the backend.

export type Orientation = "landscape" | "portrait";

export type BarPosition = "bottom";

/** Items a bar can show (`BarElement` in src-tauri/src/config.rs). */
export type BarElement = "start" | "windows" | "system" | "media" | "clock";
export type WindowsScope = "all" | "monitor";

/** What a bar needs to lay itself out (`BarContext` in src-tauri/src/bars.rs). */
export interface BarContext {
  monitor_id: string;
  orientation: Orientation;
  scale_factor: number;
  position: BarPosition;
  windows_scope: WindowsScope;
  elements: BarElement[];
  pinned: PinnedApp[];
  app_order: string[];
  max_apps: number;
  /** Widest the dock may be on its monitor, in logical pixels. */
  max_width: number;
  /** Hidden dock: shown only while the mouse touches the bottom edge of the monitor. */
  auto_hide: boolean;
  /** The album cover lights the glass around the media player. */
  media_glow: boolean;
  /** The widget Batteries is on this screen: the dock leaves the device batteries to it. */
  batteries_widget: boolean;
}

/** An app pinned to a bar (`PinnedApp` in src-tauri/src/config.rs). */
export interface PinnedApp {
  aumid: string;
  exe: string;
  name: string;
}

/** One taskbar button (`WindowInfo` in src-tauri/src/window_tracker.rs). */
export interface WindowInfo {
  id: number;
  title: string;
  monitor_id: string;
  icon_key: string;
  aumid: string;
  exe: string;
  active: boolean;
  minimized: boolean;
  /** It asks for attention: its Windows taskbar button would be flashing. */
  attention: boolean;
}

/** A popup request sent by a bar button (`PopupRequest` in src-tauri/src/popups.rs). */
export interface PopupRequest {
  /** Asking again for the same key closes the popup. */
  key: string;
  kind: "app-menu" | "apps-overflow" | "volume" | "bluetooth" | "network" | "start" | "search" | "config-issues" | "update" | "calendar" | "dock-menu" | "forecast";
  /** Horizontal centre of the clicked button, in CSS pixels from the left of its bar. */
  anchor_x: number;
  width: number;
  height: number;
  payload: unknown;
}

/** What the popup window renders (`PopupContent` in src-tauri/src/popups.rs). */
export interface PopupContent {
  key: string;
  kind: PopupRequest["kind"];
  monitor_id: string;
  payload: unknown;
}

/** Master volume (`VolumeState` in src-tauri/src/audio.rs). */
export interface VolumeState {
  /** 0 to 100. */
  level: number;
  muted: boolean;
}

/** Bluetooth radio and paired devices (`BluetoothState` in src-tauri/src/bluetooth.rs). */
export interface BluetoothDevice {
  name: string;
  connected: boolean;
  /** 0 to 100, when the device reports it. */
  battery: number | null;
  kind: "keyboard" | "mouse" | "headphones" | "gamepad" | "phone" | "other";
}

/** Where Windows' blur goes behind a page, in physical pixels (`GlassPlate` in src-tauri/src/glass.rs). */
export interface GlassPlate {
  x: number;
  y: number;
  width: number;
  height: number;
  radius: number;
  opacity: number;
  /** 1 leaves the colours behind as they are. */
  saturation: number;
  /** Width of the soft edge, 0 for a crisp one. */
  feather: number;
  /** No blur while an app window is under the glass. */
  desktop_only: boolean;
}

/** The battery of the computer (`BatteryState` in src-tauri/src/power.rs). */
export interface BatteryState {
  /** 0 to 100. */
  percent: number;
  /** On mains power: charging, or full. */
  plugged: boolean;
}

export interface BluetoothState {
  /** `null`: no Bluetooth radio on this computer. */
  on: boolean | null;
  devices: BluetoothDevice[];
}

/** Network state (`NetworkState` in src-tauri/src/network.rs). */
export interface ActiveConnection {
  kind: "wifi" | "ethernet" | "other";
  name: string;
  /** 0 to 4 for Wi-Fi. */
  signal: number | null;
}

export interface WifiNetwork {
  ssid: string;
  /** 0 to 4. */
  signal: number;
  secured: boolean;
  connected: boolean;
}

export interface NetworkState {
  connection: ActiveConnection | null;
  /** `null`: no Wi-Fi adapter. */
  wifi_on: boolean | null;
  networks: WifiNetwork[];
}

/** How often an app was opened (`AppUsage` in src-tauri/src/usage.rs). */
export interface AppUsage {
  aumid: string;
  exe: string;
  count: number;
  /** Last opening, in seconds since 1970. */
  last: number;
}

/** Payload of the `start` popup: the apps pinned on the monitor it opened on. */
export interface StartPayload {
  pinned: PinnedApp[];
  app_order: string[];
  /** Height the dock takes at the bottom of the monitor, in logical pixels. */
  dock_space: number;
}

/** An installed app of our Start menu (`StartApp` in src-tauri/src/start_menu.rs). */
export interface StartApp {
  name: string;
  /** AppUserModelID: launches the app and gives its icon. Empty for an installed program. */
  aumid: string;
  /** Executable of an app found only among the installed programs (else empty). */
  exe: string;
}

/** Language and theme in force (`UiSettings` in src-tauri/src/theme.rs). */
export interface UiSettings {
  /** `auto` (the language of Windows), `fr` or `en`. */
  language: "auto" | "fr" | "en";
  theme: string;
  /** CSS custom properties of the theme, applied over the defaults of `global.css`. */
  variables: Record<string, string>;
}

/** A problem with `config.json` or the theme (`Issue` in src-tauri/src/config_issues.rs). */
export interface ConfigIssue {
  source: "config" | "theme";
  /** Technical detail, not translated. */
  message: string;
}

/** What the settings window edits (`SettingsData` in src-tauri/src/settings.rs). */
export type BarElementName = "start" | "windows" | "system" | "media" | "clock";

export interface SettingsMonitor {
  id: string;
  /** The main monitor, listed first: the others can follow its settings. */
  primary: boolean;
  same_as_primary: boolean;
  /** Hidden dock: shown only while the mouse touches the bottom edge of the monitor. */
  auto_hide: boolean;
  /** The album cover lights the glass while music plays. */
  media_glow: boolean;
  orientation: "landscape" | "portrait";
  width: number;
  height: number;
  enabled: boolean;
  windows_scope: "all" | "monitor";
  elements: BarElementName[];
  max_apps: number;
}

export interface SettingsData {
  language: string;
  theme: string;
  hide_native_taskbar: boolean;
  themes: string[];
  /** Themes shipped with the app: chosen, but neither edited nor exported. */
  read_only_themes: string[];
  monitors: SettingsMonitor[];
}

/** What a dock app asks of the hover preview (`HoverRequest` in src-tauri/src/hover_preview.rs). */
export interface HoverRequest {
  key: string;
  anchor_x: number;
  button_width: number;
  width: number;
  height: number;
  /** An app with no window: its name is shown instead of pictures. */
  name?: string;
}

/** What the hover preview shows (`HoverContent` in src-tauri/src/hover_preview.rs). */
export interface HoverContent {
  key: string;
  monitor_id: string;
  name: string | null;
}

/** What plays now (`MediaState` in src-tauri/src/media.rs). */
export interface MediaState {
  available: boolean;
  /** Changes with the title, the artist or the app. */
  track: string;
  title: string;
  artist: string;
  playing: boolean;
  can_previous: boolean;
  can_next: boolean;
  can_toggle: boolean;
  /** Data URL of the cover, sent only when the track changed. */
  cover: string | null;
}

/** A place chosen by the user (`Place` in src-tauri/src/config.rs). */
export interface Place {
  /** What the user sees, e.g. "Lyon, France". */
  name: string;
  latitude: number;
  longitude: number;
}

/** A widget a screen can show (`WidgetKind` in src-tauri/src/config.rs). */
export type WidgetKind = "weather" | "system" | "batteries" | "timer";

/** What a widget dock shows (`WidgetContext` in src-tauri/src/widgets.rs). */
export interface WidgetContext {
  monitor_id: string;
  /** The way its monitor stands: the widget takes the sizes of the dock there. */
  orientation: Orientation;
  /** The widgets this dock holds, in order. */
  widgets: WidgetKind[];
  timer: TimerSettings;
  /** What the widget System shows, in order, and its drive (null: that of Windows). */
  system_meters: SystemMeter[];
  system_disk: string | null;
  place: Place | null;
  /** The dock is a hidden dock: the widget appears and leaves with it (`dock-visible`). */
  auto_hide: boolean;
  /** Narrow monitor: show only the essential. */
  compact: boolean;
  /** The widgets stand in the sidebar of the monitor, along this edge (null: a widget dock). */
  sidebar: SidebarEdge | null;
}

/** The edge of a monitor a sidebar stands along (`Edge` in src-tauri/src/sidebar.rs). */
export type SidebarEdge = "left" | "right";

/** The column at the side of a landscape screen (`SidebarConfig` in src-tauri/src/config.rs):
 *  `auto` takes the outer edge. */
export interface SidebarSettings {
  enabled: boolean;
  side: "auto" | SidebarEdge;
}

/** The focus timer widget (`TimerWidget` in src-tauri/src/config.rs). */
export interface TimerSettings {
  enabled: boolean;
  minutes: number;
  /** A soft chime when it ends. */
  sound: boolean;
}

/** The widget settings of one screen (`WidgetSettings` in src-tauri/src/widgets.rs). */
export interface WidgetSettings {
  /** The widgets shown, in order. */
  shown: WidgetKind[];
  /** One dock for all of them, or one each. */
  grouped: boolean;
  /** The city of the weather. */
  place: Place | null;
  timer: TimerSettings;
  /** What the widget System shows, in order, and its drive (null: that of Windows). */
  meters: SystemMeter[];
  disk: string | null;
  /** The widgets in a column at the side of the screen (landscape only). */
  sidebar: SidebarSettings;
}

/** The wallpaper of a monitor (`Wallpaper` in src-tauri/src/wallpaper.rs). */
export interface Wallpaper {
  key: string;
  /** A data URL, null when the page already has it or without a picture. */
  image: string | null;
  /** The desktop colour, `#rrggbb`. */
  color: string;
}

/** What the Wallpapers page shows (`Gallery` in src-tauri/src/wallpaper_gallery.rs). */
export interface WallpaperGallery {
  monitors: WallpaperMonitor[];
  /** A monitor shows a wallpaper of ours: the previous one can be put back. */
  can_restore: boolean;
  /** Windows runs a slideshow, which choosing a wallpaper stops. */
  slideshow: boolean;
}

export interface WallpaperMonitor {
  id: string;
  /** Physical pixels: the size the wallpaper is drawn at. */
  width: number;
  height: number;
  /** `builtin:<id>` or `custom:<name>` when WindDock's wallpaper is shown there. */
  source: string | null;
}

/** A wallpaper to draw again: its monitor changed size, or the time moved on (`Stale`). */
export interface StaleWallpaper {
  /** Monitor id. */
  id: string;
  source: string;
  width: number;
  height: number;
}

/** A picture of the user's, just imported (`Imported`). */
export interface ImportedWallpaper {
  source: string;
  /** Data URL. */
  image: string;
}

/** A figure the widget System can show (`SystemMeter` in src-tauri/src/config.rs). */
export type SystemMeter = "processor" | "memory" | "gpu" | "disk" | "network";

/** The figures of the computer (`SystemStats` in src-tauri/src/system_stats.rs). */
export interface SystemStats {
  /** 0 to 100, null until a second reading. */
  processor: number | null;
  memory: number;
  memory_used_gb: number;
  memory_total_gb: number;
  /** The busiest engine of the graphics cards, 0 to 100. */
  gpu: number | null;
  disk: { drive: string; used: number; used_gb: number; total_gb: number } | null;
  /** Bytes per second, and what comes in against the speed of the link (0 to 100). */
  network: { down: number; up: number; share: number } | null;
  /** Asked but not readable on this computer. */
  unavailable: SystemMeter[];
}

/** The weather widget settings of one monitor (`WeatherWidget` in src-tauri/src/config.rs). */
/** A newer version found on GitHub (`UpdateInfo` in src-tauri/src/updates.rs). */
export interface UpdateInfo {
  version: string;
  /** Release notes, plain text. */
  notes: string | null;
  /** Publication date, milliseconds since 1970. */
  date_ms: number | null;
}

/** State of the updates (`UpdateStatus` in src-tauri/src/updates.rs). */
export interface UpdateStatus {
  current_version: string;
  /** False while no public key is set: updates are off. */
  configured: boolean;
  available: UpdateInfo | null;
  installing: boolean;
}

/** Download progress of an update (`UpdateProgress` in src-tauri/src/updates.rs). */
export interface UpdateProgress {
  downloaded: number;
  total: number | null;
}

/** The "start with Windows" and uninstall part of the settings (`LifecycleState` in src-tauri/src/lifecycle.rs). */
export interface LifecycleState {
  start_with_windows: boolean;
  /** The Windows start-up entry is really written (installed, release build). */
  autostart_active: boolean;
  /** An uninstaller was found next to the app. */
  can_uninstall: boolean;
}
