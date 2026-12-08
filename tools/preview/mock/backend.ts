// The fake backend: answers each Tauri command from the demo data and the page's URL.
import { appKey, buildApps } from "../../../src/bar/apps";
import { draw } from "../../../src/wallpapers/render";
import * as demo from "./demo";

const query = new URLSearchParams(location.search);
const get = (name: string, fallback: string) => query.get(name) ?? fallback;
const flag = (name: string, fallback: boolean) => get(name, fallback ? "1" : "0") === "1";

const monitor = get("monitor", "display1");
const orientation = monitor === "display2" ? "portrait" : "landscape";
const theme = get("theme", "default");
/** `custom=<theme>`: a theme of one's own, copied from that one, to show the editor. */
const CUSTOM = "My glass";
const copied = query.get("custom");

const themeFiles = import.meta.glob("../../../src/themes/*.json", { eager: true }) as Record<
  string,
  { default: { variables: Record<string, string> } }
>;
const themes = Object.fromEntries(
  Object.entries(themeFiles).map(([path, file]) => [path.split("/").pop()!.replace(".json", ""), file.default.variables]),
);

const SHIPPED = ["limpid", "invisible", "chameleon", "horizon", "crystal", "midnight", "aurora", "ember", "neon", "holo", "brut", "phosphor"];
const LYON = { name: "Lyon, France", latitude: 45.76, longitude: 4.84 };
const widgetList = () => get("widgets", "weather").split(",");
/** `meters=processor,gpu,disk,network`: what the widget System shows. */
const meters = () => get("meters", "processor,memory").split(",");
/** `split=1`: each widget in its own dock (`holds=<widget>` names the one of a frame). */
const split = flag("split", false);
const holds = query.get("holds");
/** As `is_compact` in widgets.rs. */
const compact = () => window.parent.innerWidth < 1440 + 200 * (widgetList().length - 1);
/** Rings of the batteries are narrower than a picture with two lines of text. */
const widgetsWidth = () =>
  widgetList().reduce((sum, name) => sum + (name === "batteries" ? 140 : compact() ? 112 : 160), 0) +
  (split ? 22 * (widgetList().length - 1) : 0);
/** `sidebar=left|right`: the widgets of the main screen stand in a sidebar along that edge. */
const sidebar = query.get("sidebar");
/** A first start: nothing pinned, nothing open. */
const fresh = flag("fresh", false);

export function windowLabel(): string {
  const kind = get("window", "bar");
  if (kind === "bar") return `bar-${monitor}`;
  if (kind === "widget") return `widget-${holds ?? monitor}`;
  if (kind === "sidebar") return `sidebar-${monitor}`;
  if (kind === "hover") return "hover-preview";
  return kind;
}

/** Tells the stage how tall the content of this sidebar is: the backend would size the window. */
function resizeColumn(height: number) {
  const stage = (window.parent as unknown as { __stage?: { column(frame: Element, height: number): void } }).__stage;
  if (stage && window.frameElement) stage.column(window.frameElement, height);
}

/** Tells the stage how wide the content of this frame is: the backend would size the window. */
function resize(width: number) {
  const stage = (window.parent as unknown as { __stage?: { resize(frame: Element, width: number): void } }).__stage;
  if (stage && window.frameElement) stage.resize(window.frameElement, width);
}

const barContext = {
  monitor_id: monitor,
  orientation,
  scale_factor: 1,
  position: "bottom",
  windows_scope: "monitor",
  // `elements=windows,clock`: another set or order than the demo's.
  elements: query.get("elements")?.split(",") ?? demo.ELEMENTS,
  pinned: fresh ? [] : demo.PINNED,
  app_order: [],
  max_apps: 8,
  // The margins of bars.rs, on the screen of the preview: the main dock also leaves room for
  // the widgets beside it (about their width, compact or not, and the gap).
  max_width: window.parent.innerWidth - 48 - (monitor === "display1" && get("widget", "1") === "1" ? 22 + widgetsWidth() : 0),
  auto_hide: false,
  // `glow=0`: the album cover does not light the glass.
  media_glow: flag("glow", true),
  // As bars.rs: the widget Batteries on this screen takes the device batteries off the dock.
  batteries_widget: monitor === "display1" && get("widget", "1") === "1" && widgetList().includes("batteries"),
};

function popupContent() {
  const kind = get("kind", "volume");
  const entries = buildApps(demo.WINDOWS, demo.PINNED, []);
  const payloads: Record<string, unknown> = {
    "app-menu": {
      entry: entries.find((entry) => entry.key === appKey(demo.PINNED[1].aumid, demo.PINNED[1].exe)),
      monitorId: monitor,
      pinned: demo.PINNED,
      appOrder: entries.map((entry) => entry.key),
    },
    "apps-overflow": { entries: entries.slice(5) },
    start: { pinned: fresh ? [] : demo.PINNED, app_order: [], dock_space: Number(get("dock_space", "92")) },
    search: { query: get("q", "co") },
    forecast: { place: { name: "Lyon, Auvergne-Rhône-Alpes, France", latitude: 45.76, longitude: 4.84 } },
  };
  return { key: kind, kind, monitor_id: monitor, payload: payloads[kind] ?? null };
}

const bluetooth = {
  on: true,
  devices: [
    { name: "Compact Keyboard", connected: flag("devices", true), battery: 82, kind: "keyboard" },
    { name: "Wireless Mouse", connected: flag("devices", true), battery: 46, kind: "mouse" },
    { name: "Studio Headphones", connected: flag("devices", true), battery: 18, kind: "headphones" },
    { name: "Gamepad", connected: false, battery: null, kind: "gamepad" },
  ],
};

const network = {
  connection: { kind: "wifi", name: "Home", signal: 4 },
  wifi_on: true,
  networks: [
    { ssid: "Home", signal: 4, secured: true, connected: true },
    { ssid: "Studio 5G", signal: 3, secured: true, connected: false },
    { ssid: "Library", signal: 2, secured: false, connected: false },
    { ssid: "Guest", signal: 1, secured: true, connected: false },
  ],
};

const settings = {
  language: get("lang", "en"),
  theme: copied ? CUSTOM : theme,
  hide_native_taskbar: true,
  // The order of theme.rs.
  themes: ["default", ...SHIPPED, ...(copied ? [CUSTOM] : [])],
  read_only_themes: SHIPPED,
  monitors: (["display1", "display2"] as const).map((id, index) => ({
    id,
    primary: index === 0,
    same_as_primary: index !== 0,
    auto_hide: false,
    media_glow: true,
    orientation: index === 0 ? "landscape" : "portrait",
    width: index === 0 ? 2560 : 1440,
    height: index === 0 ? 1440 : 2560,
    enabled: true,
    windows_scope: "monitor",
    elements: demo.ELEMENTS,
    max_apps: 8,
  })),
};

/** `chosen=dunes`: WindDock's wallpaper on every screen, as after a choice in the settings. */
const chosen: Record<string, string | null> = {
  display1: query.has("chosen") ? `builtin:${get("chosen", "")}` : null,
  display2: query.has("chosen") ? `builtin:${get("chosen", "")}` : null,
};

/** The stage's wallpaper for the dock's colours; `wall=builtin:<id>` is drawn as it is. */
async function desktop() {
  const wall = get("wall", "dark");
  const image = wall.startsWith("builtin:")
    ? (await draw(wall, 640, 360)).toDataURL()
    : demo.wallpaperPicture(wall);
  return { key: wall, image, color: "#14202f" };
}

type Answer = (args: Record<string, unknown>, headers: Record<string, string>) => unknown;

const answers: Record<string, Answer> = {
  ui_settings: () => ({ language: get("lang", "en"), theme, variables: themes[theme] ?? {} }),
  theme_variables: (args) => themes[args.name === CUSTOM && copied ? copied : String(args.name)] ?? {},
  bar_context: () => barContext,
  // `calm=1`: nothing minimized (for the pictures of the README).
  // `attention=1`: the terminal and a chat ask for attention.
  list_windows: () => {
    if (fresh) return [];
    let windows = flag("calm", false) ? demo.WINDOWS.map((item) => ({ ...item, minimized: false })) : demo.WINDOWS;
    if (flag("attention", false)) windows = windows.map((item) => ({ ...item, attention: item.id === 4 || item.id === 6 }));
    return windows;
  },
  get_icon: (args) => {
    const key = String(args.key);
    const id = Object.keys(demo.ICONS).find((name) => key.includes(`\\${name}.exe`) || key.startsWith(`demo.${name}`));
    return id ? demo.ICONS[id] : null;
  },
  capture_window: (args) => demo.shot(Number(args.id), flag("calm", false)),
  window_tabs: (args) => ({ 1: 12, 2: 4 })[Number(args.id) as 1 | 2] ?? null,
  media_state: (args) => ({
    available: flag("media", true),
    track: "blue-hour",
    title: "Blue Hour",
    artist: "Tidal Maps",
    playing: true,
    can_previous: true,
    can_next: true,
    can_toggle: true,
    cover: args.known === "blue-hour" ? null : demo.COVER,
  }),
  // `radios=0`: Bluetooth and Wi-Fi switched off.
  bluetooth_state: () => (flag("radios", true) ? bluetooth : { on: false, devices: [] }),
  // `battery=64` (and `plugged=1`): a laptop. None by default, as on the demo desktop.
  battery_state: () =>
    query.has("battery") ? { percent: Number(get("battery", "64")), plugged: flag("plugged", false) } : null,
  network_state: () => (flag("radios", true) ? network : { connection: null, wifi_on: false, networks: [] }),
  // `wired=1`: Ethernet; `signal=2`: a weaker Wi-Fi; `radios=0`: offline.
  network_link: () => {
    if (!flag("radios", true)) return null;
    if (flag("wired", false)) return { kind: "ethernet", name: "Office", signal: null };
    return { ...network.connection, signal: Number(get("signal", "4")) };
  },
  wifi_scan: () => network,
  // `volume=20`, `muted=1`.
  get_volume: () => ({ level: Number(get("volume", "64")), muted: flag("muted", false) }),
  popup_request: popupContent,
  hover_request: () =>
    (window.parent as unknown as { __hover?: unknown }).__hover ?? {
      key: appKey(demo.PINNED[1].aumid, demo.PINNED[1].exe),
      monitor_id: monitor,
      name: null,
    },
  list_start_apps: () => demo.START_APPS,
  frequent_apps: () => (fresh ? [] : demo.FREQUENT),
  config_issues: () =>
    flag("issues", false) ? [{ source: "theme", message: "expected `,` or `}` at line 3 column 5" }] : [],
  update_status: () => ({
    current_version: "1.0.0",
    configured: true,
    available: flag("update", false)
      ? { version: "1.1.0", notes: "Smoother animations.\nNew themes.\nFixes for portrait monitors.", date_ms: Date.now() }
      : null,
    installing: false,
  }),
  check_for_update: () => answers.update_status({}, {}),
  get_settings: () => settings,
  // `installed=0`: as in a development build.
  lifecycle_state: () => ({
    start_with_windows: true,
    autostart_active: flag("installed", true),
    can_uninstall: flag("installed", true),
  }),
  bug_report_info: () => ({ version: "1.0.0", windows: "Windows 11 (26100)", log: ["[info] WindDock started"] }),
  // `widgets=weather,system,batteries,timer`: which ones are on and in what order (the weather
  // alone by default).
  get_widgets: () => ({
    shown: widgetList(),
    grouped: !split,
    place: LYON,
    meters: meters(),
    disk: null,
    timer: { enabled: widgetList().includes("timer"), minutes: 25, sound: true },
    sidebar: { enabled: Boolean(sidebar), side: sidebar ?? "auto" },
  }),
  widget_context: () => ({
    monitor_id: monitor,
    orientation,
    widgets: holds ? [holds] : widgetList(),
    timer: { enabled: true, minutes: 25, sound: false },
    system_meters: meters(),
    system_disk: null,
    place: fresh ? null : LYON,
    auto_hide: false,
    compact: compact(),
    sidebar: null,
  }),
  sidebar_context: () => ({
    monitor_id: monitor,
    orientation,
    widgets: widgetList(),
    timer: { enabled: true, minutes: 25, sound: false },
    system_meters: meters(),
    system_disk: null,
    place: fresh ? null : LYON,
    auto_hide: false,
    compact: false,
    sidebar: sidebar ?? "right",
  }),
  // The colours of the stage's wallpaper (`wall=`), roughly as it draws it.
  wallpaper: desktop,
  // `screens=1`: a single screen; `slideshow=1`.
  wallpaper_gallery: () => ({
    monitors: [
      { id: "display1", width: 2560, height: 1440, source: chosen.display1 },
      { id: "display2", width: 1440, height: 2560, source: chosen.display2 },
    ].slice(0, Number(get("screens", "2"))),
    can_restore: Boolean(chosen.display1 || chosen.display2),
    slideshow: flag("slideshow", false),
  }),
  stale_wallpapers: () => [],
  apply_wallpaper: (_args, headers) => {
    chosen[headers.monitor] = headers.source;
  },
  restore_wallpapers: () => {
    chosen.display1 = chosen.display2 = null;
  },
  // `cpu=92`: a busy processor.
  system_stats: () => ({
    processor: Number(get("cpu", "17")),
    memory: 46,
    memory_used_gb: 7.4,
    memory_total_gb: 16,
    gpu: 38,
    disk: { drive: "C:", used: 64, used_gb: 305, total_gb: 476 },
    network: { down: 2_400_000, up: 180_000, share: 2 },
    // `gpu=0`: a computer without the counters of the graphics card.
    unavailable: flag("gpu", true) ? [] : ["gpu"],
  }),
  system_drives: () => ["C:", "D:"],
  set_bar_width: (args) => resize(Number(args.width)),
  // The stage blurs the wallpaper under the glass, as Windows would (`blur=0`: no blur).
  set_glass: (args) => {
    const on = args.plate !== null && flag("blur", true);
    (window.parent as unknown as { __stage?: { glass(frame: Element, plate: unknown): void } }).__stage?.glass(
      window.frameElement as Element,
      on ? args.plate : null,
    );
    return on;
  },
  // The stage places the preview window as hover_preview.rs would.
  show_hover_preview: (args) =>
    (window.parent as unknown as { __stage?: { hover(frame: Element, request: unknown): void } }).__stage?.hover(
      window.frameElement as Element,
      args.request,
    ),
  set_widget_width: (args) => resize(Number(args.width)),
  set_sidebar_height: (args) => resizeColumn(Number(args.height)),
};

export function answer(command: string, args: Record<string, unknown>, headers: Record<string, string> = {}): unknown {
  return answers[command]?.(args, headers) ?? null;
}
