// Lays the preview pages over a drawn wallpaper, where the backend would put the windows.
//
// URL: index.html?scene=desktop|start|popup|hover|settings|welcome&monitor=display1|display2
//      &theme=<name>&lang=fr|en&wall=dark|light&media=0|1&windows=1&widget=0|1&sidebar=left|right
//      &kind=<popup>&anchor=<aria-label>&page=<settings page number>
import { shot } from "./mock/demo";
import { momentOf } from "../../src/wallpapers/catalog";
import { currentMoment } from "../../src/wallpapers/moment";
import { draw } from "../../src/wallpapers/render";

const query = new URLSearchParams(location.search);
const get = (name: string, fallback: string) => query.get(name) ?? fallback;
const scene = get("scene", "desktop");
const monitor = get("monitor", "display1");
const screen = document.getElementById("screen")!;

/** Margins of bars.rs, popups.rs, hover_preview.rs, widgets.rs and sidebar.rs, in logical pixels. */
const MARGIN_BOTTOM = 20;
const MARGIN_TOP = 16;
const POPUP_GAP = 10;
const WIDGET_GAP = 22;
const EDGE = 8;

/** The sizes the dock asks for: the most a popup may take (it hugs its content). */
const SIZES: Record<string, [number, number]> = {
  volume: [280, 200],
  bluetooth: [300, 420],
  network: [300, 440],
  "app-menu": [230, 220],
  "apps-overflow": [260, 136],
  "config-issues": [340, 320],
  update: [340, 420],
  calendar: [280, 480],
  "dock-menu": [264, 300],
  forecast: [320, 440],
  search: [400, 500],
};

/** A busy, colourful backdrop: what shows through the glass, and how it blurs. */
function colourful() {
  const blobs = [
    [180, 940, 260, "#ff5f6d"], [430, 880, 190, "#ffc371"], [640, 985, 230, "#42e695"],
    [860, 900, 210, "#3bb2ff"], [1090, 975, 250, "#a56bff"], [1330, 890, 200, "#ff6fd8"],
    [1520, 980, 240, "#ffd200"],
  ];
  const stripes = Array.from({ length: 24 }, (_, i) => `<rect x="${i * 72}" y="860" width="18" height="160" fill="#fff" opacity=".55"/>`).join("");
  screen.insertAdjacentHTML(
    "beforeend",
    `<svg viewBox="0 0 1600 1000" preserveAspectRatio="xMidYMax slice">
      <rect width="1600" height="1000" fill="#1a1730"/>
      ${blobs.map(([x, y, r, c]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`).join("")}
      ${stripes}
    </svg>`,
  );
}

/** `wall=builtin:<id>`: one of WindDock's own wallpapers, drawn for the stage's size (and, if it
 *  follows the time, at the `at=` of the pages). */
async function builtIn(source: string) {
  const at = new Date(`2026-03-12T${get("at", "09:41")}:00`);
  const moment = momentOf(source) && currentMoment(at);
  const picture = await draw(source, innerWidth * devicePixelRatio, innerHeight * devicePixelRatio, undefined, moment);
  Object.assign(picture.style, { position: "absolute", inset: "0", width: "100%", height: "100%" });
  screen.append(picture);
}

function wallpaper(kind: string) {
  if (kind.startsWith("builtin:")) return builtIn(kind);
  if (kind === "colour") return colourful();
  const [sky, horizon, far, middle, near] =
    kind === "forest"
      ? ["#0f2a1d", "#d8c46a", "#8fb35a", "#2f6b3a", "#14301f"]
      : kind === "light"
      ? ["#bcd7ee", "#f4ede1", "#a8bfd3", "#8aa5bd", "#6d89a3"]
      : kind === "dusk"
        ? ["#1b1f4b", "#e8927c", "#6b4a78", "#41335f", "#1d1a3a"]
        : ["#14202f", "#52697c", "#2b3d50", "#1d2b3c", "#111b28"];
  const hills = (color: string, y: number, a: number, b: number) =>
    `<path d="M0 ${y} C 220 ${y - a} 420 ${y + b} 700 ${y - b} S 1240 ${y - a} 1600 ${y - 20} V 1000 H 0 Z" fill="${color}"/>`;
  screen.insertAdjacentHTML(
    "beforeend",
    `<svg viewBox="0 0 1600 1000" preserveAspectRatio="xMidYMax slice">
      <defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${sky}"/><stop offset=".75" stop-color="${horizon}"/></linearGradient></defs>
      <rect width="1600" height="1000" fill="url(#sky)"/>
      <circle cx="1180" cy="${kind === "dusk" ? 520 : 300}" r="${kind === "dusk" ? 96 : 56}" fill="${kind === "dusk" ? "#ffd9a8" : "#fff"}" opacity="${kind === "dusk" ? 0.9 : kind === "light" ? 0.7 : 0.25}"/>
      ${hills(far, 640, 150, 40)}${hills(middle, 760, 90, 90)}${hills(near, 880, 130, 30)}
    </svg>`,
  );
}

function element<K extends keyof HTMLElementTagNameMap>(tag: K, style: Partial<CSSStyleDeclaration>, className = "") {
  const node = document.createElement(tag);
  node.className = className;
  Object.assign(node.style, style);
  screen.append(node);
  return node;
}

function desktopWindow(x: number, y: number, width: number, height: number, title: string, id: number) {
  const node = element("div", { left: `${x}px`, top: `${y}px`, width: `${width}px`, height: `${height}px` }, "window");
  node.innerHTML = `<div class="titlebar"><span>${title}</span><span>─□✕</span></div><img src="${shot(id)}" alt="">`;
}

function frame(params: Record<string, string>, style: Partial<CSSStyleDeclaration>) {
  const node = element("iframe", style);
  const search = new URLSearchParams(query);
  for (const [name, value] of Object.entries(params)) search.set(name, value);
  node.src = `./app.html?${search}`;
  node.setAttribute("allowtransparency", "true");
  return node;
}

const loaded = (node: HTMLIFrameElement) => new Promise<void>((done) => node.addEventListener("load", () => done()));
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** A length token of a page (`--bar-height`, `--dock-shadow-space`...), in pixels. */
function token(node: HTMLIFrameElement, name: string, fallback: number) {
  const root = node.contentDocument?.documentElement;
  const value = root ? parseFloat(node.contentWindow!.getComputedStyle(root).getPropertyValue(name)) : NaN;
  return Number.isFinite(value) ? value : fallback;
}

const widths = new Map<HTMLIFrameElement, number>();
type Plate = { x: number; y: number; width: number; height: number; radius: number; opacity: number; saturation: number; feather: number };
const plates = new Map<HTMLIFrameElement, { plate: Plate; node: HTMLDivElement }>();
let dock: HTMLIFrameElement | null = null;
/** The widget docks, and the side of the dock each is stuck to (`sides=left,right`). */
let widgets: { node: HTMLIFrameElement; side: "left" | "right" }[] = [];
/** The sidebar (`sidebar=left|right`), and the height of its content. */
let column: { node: HTMLIFrameElement; edge: "left" | "right"; height?: number } | null = null;

/** Windows' blur behind a page (`glass.rs`), drawn under its frame with a CSS backdrop filter. */
function drawGlass() {
  for (const [from, { plate, node }] of plates) {
    // The page sends physical pixels.
    const scale = from.contentWindow?.devicePixelRatio ?? 1;
    // A soft edge, half in and half out, as the layers of glass.rs make it.
    const feather = plate.feather / scale;
    const fade = (to: string) => `linear-gradient(${to}, transparent, #000 ${feather}px, #000 calc(100% - ${feather}px), transparent)`;
    Object.assign(node.style, {
      left: `${from.offsetLeft + plate.x / scale - feather / 2}px`,
      top: `${from.offsetTop + plate.y / scale - feather / 2}px`,
      width: `${plate.width / scale + feather}px`,
      height: `${plate.height / scale + feather}px`,
      borderRadius: `${plate.radius / scale + feather / 2}px`,
      maskImage: feather > 0 ? `${fade("to right")}, ${fade("to bottom")}` : "none",
      maskComposite: "intersect",
      opacity: `${plate.opacity}`,
      backdropFilter: `blur(30px) saturate(${plate.saturation})`,
      zIndex: `${Number(from.style.zIndex || 1) - 1}`,
    });
  }
}

/** Places the dock and its widgets the way bars.rs and widgets.rs do: the widgets stacked
 *  outwards from each side of the dock, which moves over to leave them room. */
function place() {
  if (!dock || !widths.has(dock)) return;
  const space = token(dock, "--dock-shadow-space", 16);
  const height = token(dock, monitor === "display2" ? "--bar-height-portrait" : "--bar-height", 72);
  const top = innerHeight - MARGIN_BOTTOM - height - space;
  // bars.rs never makes a dock wider than its monitor: the rest would be cut.
  const width = Math.min(widths.get(dock)!, innerWidth - 48);
  const measured = widgets.filter(({ node }) => widths.has(node));
  const room = (side: "left" | "right") =>
    measured.filter((one) => one.side === side).reduce((sum, { node }) => sum + WIDGET_GAP + widths.get(node)!, 0);
  // Centred, unless the widgets beside it need it to move over.
  const left = Math.round(
    Math.max(24 + room("left"), Math.min((innerWidth - width) / 2, innerWidth - 24 - room("right") - width)),
  );
  const show = (node: HTMLIFrameElement, x: number, own: number) =>
    Object.assign(node.style, {
      left: `${x - space}px`,
      top: `${top}px`,
      width: `${own + 2 * space}px`,
      height: `${height + 2 * space}px`,
    });
  show(dock, left, width);
  // As sidebar.rs: as thick as the dock is high, centred between the top and the dock's strip.
  if (column?.height) {
    const thick = token(dock, "--bar-height", 72);
    const room = top + space - MARGIN_TOP - MARGIN_BOTTOM;
    const tall = Math.min(column.height, room);
    const x = column.edge === "left" ? MARGIN_BOTTOM : innerWidth - MARGIN_BOTTOM - thick;
    Object.assign(column.node.style, {
      left: `${x - space}px`,
      top: `${Math.round(MARGIN_BOTTOM + (room - tall) / 2 - space)}px`,
      width: `${thick + 2 * space}px`,
      height: `${tall + 2 * space}px`,
    });
  }
  let right = left + width + WIDGET_GAP;
  let leftEdge = left - WIDGET_GAP;
  for (const { node, side } of measured) {
    const own = widths.get(node)!;
    if (side === "right") {
      show(node, Math.min(right, innerWidth - own - 24), own);
      right += own + WIDGET_GAP;
    } else {
      show(node, Math.max(leftEdge - own, 24), own);
      leftEdge -= own + WIDGET_GAP;
    }
  }
  drawGlass();
}

let preview: HTMLIFrameElement | null = null;

(window as unknown as { __stage: unknown }).__stage = {
  glass(from: HTMLIFrameElement, plate: Plate | null) {
    const drawn = plates.get(from);
    if (!plate) {
      drawn?.node.remove();
      plates.delete(from);
      return;
    }
    const node = drawn?.node ?? element("div", { position: "absolute", pointerEvents: "none" });
    plates.set(from, { plate, node });
    drawGlass();
  },
  resize(node: HTMLIFrameElement, width: number) {
    widths.set(node, Math.round(width));
    place();
  },
  column(node: HTMLIFrameElement, height: number) {
    if (column?.node === node) column.height = Math.round(height);
    place();
  },
  /** A hover preview asked by the dock page `from`, placed as hover_preview.rs does. */
  hover(from: HTMLIFrameElement, request: { key: string; anchor_x: number; width: number; height: number; name?: string }) {
    const bounds = from.getBoundingClientRect();
    const space = token(from, "--dock-shadow-space", 16);
    const left = Math.min(Math.max(bounds.left + request.anchor_x - request.width / 2, EDGE), innerWidth - EDGE - request.width);
    const bottom = bounds.top + space - POPUP_GAP;
    (window as unknown as { __hover: unknown }).__hover = { key: request.key, monitor_id: monitor, name: request.name ?? null };
    preview?.remove();
    preview = frame(
      { window: "hover" },
      { left: `${Math.round(left)}px`, top: `${Math.round(bottom - request.height)}px`, width: `${request.width}px`, height: `${request.height}px`, zIndex: "6" },
    );
  },
};

async function addDock() {
  dock = frame({ window: "bar" }, { left: "0", top: "-400px", width: "400px", height: "104px", zIndex: "5" });
  await loaded(dock);
  const edge = query.get("sidebar");
  if (edge && monitor === "display1") {
    // The page takes its width from the window: give it the dock's height from the start.
    column = {
      node: frame({ window: "sidebar" }, { left: "0", top: "-900px", width: "104px", height: "600px", zIndex: "5" }),
      edge: edge === "left" ? "left" : "right",
    };
    await loaded(column.node);
  } else if (get("widget", monitor === "display1" ? "1" : "0") === "1") {
    // `split=1`: one dock per widget; otherwise one for all of them.
    const kinds = get("split", "0") === "1" ? get("widgets", "weather").split(",") : [null];
    const sides = get("sides", "").split(",");
    widgets = kinds.map((kind, index) => ({
      node: frame(kind ? { window: "widget", holds: kind } : { window: "widget" }, {
        left: "0",
        top: "-400px",
        width: "192px",
        height: "104px",
        zIndex: "5",
      }),
      side: sides[index] === "left" ? "left" : "right",
    }));
    await Promise.all(widgets.map(({ node }) => loaded(node)));
  }
  await wait(700);
  place();
}

/** A button of the dock page, by its accessible name. */
function dockButton(label: string): Element | null {
  return (
    dock?.contentDocument?.querySelector(`[aria-label="${label}"]`) ??
    dock?.contentDocument?.querySelector(`[aria-label^="${label}"]`) ??
    dock?.contentDocument?.querySelector(`[title="${label}"]`) ??
    null
  );
}

/** Centre of an element of a frame, in stage pixels. */
function centre(node: HTMLIFrameElement, target: Element) {
  const outer = node.getBoundingClientRect();
  const inner = target.getBoundingClientRect();
  return { x: outer.left + inner.left + inner.width / 2, y: outer.top + inner.top + inner.height / 2 };
}

/** Puts a window of `width` x `height` over the dock, centred on the button `label`. */
function over(label: string, params: Record<string, string>, width: number, height: number) {
  if (!dock) return null;
  const button = dockButton(label);
  // "widget": a popup of the weather widget.
  const widget = widgets[0]?.node;
  const card = label === "widget" ? widget?.contentDocument?.querySelector("#root > div") : null;
  const x = card ? centre(widget!, card).x : button ? centre(dock, button).x : innerWidth / 2;
  const space = token(dock, "--dock-shadow-space", 16);
  const bottom = dock.getBoundingClientRect().top + space - POPUP_GAP;
  const left = Math.min(Math.max(x - width / 2, EDGE), innerWidth - EDGE - width);
  return frame(params, {
    left: `${Math.round(left)}px`,
    top: `${Math.round(bottom - height)}px`,
    width: `${width}px`,
    height: `${height}px`,
    zIndex: "6",
  });
}

/** Where the mouse can be sent for a hover or a click (read by shot.mjs). */
function targets() {
  const found: Record<string, { x: number; y: number }> = {};
  const add = (name: string, node: HTMLIFrameElement | null, selector: string, index = 0) => {
    const target = node?.contentDocument?.querySelectorAll(selector)[index];
    if (node && target) found[name] = centre(node, target);
  };
  const apps = dock?.contentDocument?.querySelectorAll("[data-key]").length ?? 0;
  for (let index = 0; index < apps; index++) add(`app${index}`, dock, "[data-key]", index);
  add("clock", dock, "button[title] span span");
  add("dock", dock, "#root > div");
  widgets.forEach(({ node }, index) => add(index ? `widget${index}` : "widget", node, "#root > div"));
  add("sidebar", column?.node ?? null, "#root > div");
  return found;
}

async function main() {
  await wallpaper(get("wall", "dark"));
  if (get("windows", "0") === "1") {
    const portrait = monitor === "display2";
    const width = portrait ? innerWidth * 0.78 : innerWidth * 0.38;
    desktopWindow(innerWidth * (portrait ? 0.08 : 0.11), innerHeight * 0.09, width, innerHeight * (portrait ? 0.3 : 0.52), "Browser", 1);
    desktopWindow(
      portrait ? innerWidth * 0.14 : innerWidth * 0.51,
      innerHeight * (portrait ? 0.45 : 0.2),
      width,
      innerHeight * (portrait ? 0.3 : 0.52),
      "Code Editor",
      3,
    );
  }

  if (scene === "settings" || scene === "welcome") {
    const [width, height] = scene === "settings" ? [760, 680] : [760, 580];
    const left = Math.round((innerWidth - width) / 2);
    const top = Math.round((innerHeight - height) / 2);
    const bar = element("div", { left: `${left}px`, top: `${top - 34}px`, width: `${width}px`, height: `${height + 34}px` }, "window");
    bar.innerHTML = `<div class="titlebar"><span>WindDock</span><span>─□✕</span></div>`;
    const page = frame({ window: scene }, { left: `${left}px`, top: `${top}px`, width: `${width}px`, height: `${height}px` });
    await loaded(page);
    await wait(600);
    const index = Number(get("page", "0"));
    if (index) (page.contentDocument?.querySelectorAll("nav button")[index] as HTMLElement | undefined)?.click();
    // The backend sets the title bar from the theme's `--color-scheme`.
    const light = getComputedStyle(page.contentDocument!.documentElement).getPropertyValue("--color-scheme").trim() === "light";
    if (light) bar.firstElementChild!.setAttribute("data-light", "");
    (window as unknown as { __page: HTMLIFrameElement }).__page = page;
  } else if (scene === "start") {
    element("div", { zIndex: "2" }, "blur");
    const page = frame({ window: "popup", kind: get("kind", "start") }, { left: "0", top: "0", width: "100%", height: "100%", zIndex: "3" });
    await loaded(page);
    await addDock();
  } else {
    await addDock();
    if (scene === "popup") {
      const kind = get("kind", "volume");
      const [width, height] = SIZES[kind] ?? [280, 200];
      const labels: Record<string, string> = { volume: "Volume", bluetooth: "Bluetooth", network: "Wi-Fi", "app-menu": "Browser", calendar: "Show the calendar", forecast: "widget" };
      const node = over(get("anchor", labels[kind] ?? "Volume"), { window: "popup", kind }, width, height);
      if (node) await loaded(node);
    }
    if (scene === "hover") {
      const node = over(get("anchor", "Browser"), { window: "hover" }, 2 * 220 + 8, 6 + 124 + 34);
      if (node) await loaded(node);
    }
  }

  await wait(900);
  (window as unknown as { __targets: unknown }).__targets = targets();
  (window as unknown as { __ready: boolean }).__ready = true;
}

void main();
