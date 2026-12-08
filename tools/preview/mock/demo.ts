// Demo data: invented apps, windows and devices. No real brand, no personal data.
import type { BarElement, PinnedApp, WindowInfo } from "../../../src/types";

const svg = (body: string, size = "0 0 64 64") =>
  `data:image/svg+xml;utf8,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="${size}">${body}</svg>`)}`;

const tile = (top: string, bottom: string, inner: string) =>
  svg(
    `<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${top}"/><stop offset="1" stop-color="${bottom}"/></linearGradient></defs>` +
      `<rect x="2" y="2" width="60" height="60" rx="14" fill="url(#g)"/>${inner}`,
  );

const stroke = 'fill="none" stroke="#fff" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"';

/** One drawn icon per demo app. */
export const ICONS: Record<string, string> = {
  files: svg(
    '<path d="M4 14a6 6 0 0 1 6-6h14l7 7h23a6 6 0 0 1 6 6v6H4z" fill="#e8a923"/>' +
      '<rect x="4" y="20" width="56" height="36" rx="6" fill="#ffd257"/><rect x="4" y="20" width="56" height="9" rx="4" fill="#ffe08a"/>',
  ),
  browser: svg(
    '<circle cx="32" cy="32" r="29" fill="#1f7ae0"/><circle cx="32" cy="32" r="22" fill="#eaf4ff"/>' +
      '<path d="M44 20 37 37 20 44l7-17z" fill="#1f7ae0"/><path d="M44 20 27 27l10 10z" fill="#ff5a4d"/>',
  ),
  editor: tile("#2d6cdf", "#17408f", `<path d="m24 22-11 10 11 10M40 22l11 10-11 10" ${stroke}/><path d="m35 18-6 28" ${stroke}/>`),
  terminal: tile("#3a3f4a", "#14161b", `<path d="m16 22 11 9-11 9" ${stroke}/><path d="M32 44h16" ${stroke}/>`),
  music: tile("#ff6b81", "#d61f5c", `<path d="M26 44V20l22-5v23" ${stroke}/><circle cx="21" cy="45" r="6" fill="#fff"/><circle cx="43" cy="39" r="6" fill="#fff"/>`),
  notes: svg(
    '<rect x="8" y="4" width="48" height="56" rx="8" fill="#fdfcf7"/><rect x="8" y="4" width="48" height="15" rx="8" fill="#ffc93c"/><rect x="8" y="12" width="48" height="7" fill="#ffc93c"/>' +
      '<path d="M17 31h30M17 40h30M17 49h19" stroke="#b9b4a5" stroke-width="3.5" stroke-linecap="round"/>',
  ),
  chat: tile("#3ddc84", "#12975a", '<path d="M32 14c-12 0-21 7-21 16 0 5 3 10 8 13l-2 8 9-5q3 1 6 1c12 0 21-8 21-17s-9-16-21-16Z" fill="#fff"/>'),
  photos: svg(
    '<rect x="4" y="8" width="56" height="48" rx="10" fill="#e9f3fb"/><circle cx="22" cy="23" r="7" fill="#ffb020"/>' +
      '<path d="m4 46 17-15 13 12 8-7 18 15v-1a10 10 0 0 1-10 6H14a10 10 0 0 1-10-6Z" fill="#2f9e8f"/>',
  ),
  calculator: tile(
    "#8b93a7",
    "#4b5165",
    '<rect x="15" y="13" width="34" height="11" rx="3" fill="#fff"/>' +
      [30, 40, 50].map((y) => [18, 30, 42].map((x) => `<rect x="${x - 3}" y="${y}" width="8" height="6" rx="2" fill="#fff"/>`).join("")).join(""),
  ),
  mail: tile("#4fb3ff", "#1466d6", `<rect x="13" y="19" width="38" height="27" rx="4" ${stroke}/><path d="m15 23 17 13 17-13" ${stroke}/>`),
  video: tile("#ff9d42", "#e0541b", '<path d="M25 19v26l23-13Z" fill="#fff"/>'),
  settings: tile("#aab2c0", "#6b7383", `<circle cx="32" cy="32" r="9" ${stroke}/><path d="M32 13v6M32 45v6M13 32h6M45 32h6M19 19l4 4M41 41l4 4M45 19l-4 4M23 41l-4 4" ${stroke}/>`),
};

const exe = (id: string) => `C:\\Program Files\\Demo\\${id}.exe`;
export const iconKey = (id: string) => `demo.${id}\n${exe(id)}\n`;

export const NAMES: Record<string, string> = {
  files: "Files",
  browser: "Browser",
  editor: "Code Editor",
  terminal: "Terminal",
  music: "Music",
  notes: "Notes",
  chat: "Chat",
  photos: "Photos",
  calculator: "Calculator",
  mail: "Mail",
  video: "Video",
  settings: "Control Center",
};

export const PINNED: PinnedApp[] = ["files", "browser", "editor", "terminal", "music", "notes"].map((id) => ({
  aumid: `demo.${id}`,
  exe: exe(id),
  name: NAMES[id],
}));

const win = (id: number, app: string, title: string, monitor_id: string, state: Partial<WindowInfo> = {}): WindowInfo => ({
  id,
  title,
  monitor_id,
  icon_key: iconKey(app),
  aumid: `demo.${app}`,
  exe: exe(app),
  active: false,
  minimized: false,
  attention: false,
  ...state,
});

export const WINDOWS: WindowInfo[] = [
  win(1, "browser", "Mountain trails: a weekend guide", "display1"),
  win(2, "browser", "Slow-cooked winter recipes", "display1"),
  win(3, "editor", "bars.rs - winddock", "display1", { active: true }),
  win(4, "terminal", "cargo check", "display1"),
  win(5, "files", "Pictures", "display2", { minimized: true }),
  win(6, "chat", "Design team", "display2"),
  win(7, "notes", "Release checklist", "display2"),
];

export const START_APPS = Object.keys(NAMES).map((id) => ({ name: NAMES[id], aumid: `demo.${id}`, exe: exe(id) }));

export const FREQUENT = ["chat", "photos", "calculator", "mail", "video"].map((id, index) => ({
  aumid: `demo.${id}`,
  exe: exe(id),
  count: 40 - index * 5,
  last: 1_700_000_000,
}));

export const ELEMENTS: BarElement[] = ["start", "windows", "media", "system", "clock"];

/** The stage's wallpapers, as flat stripes of their colours. */
export function wallpaperPicture(kind: string): string {
  const colours: Record<string, string[]> = {
    dusk: ["#1b1f4b", "#e8927c", "#6b4a78", "#41335f", "#1d1a3a"],
    light: ["#bcd7ee", "#f4ede1", "#a8bfd3", "#8aa5bd", "#6d89a3"],
    colour: ["#ff5f6d", "#ffc371", "#42e695", "#3bb2ff", "#a56bff", "#ff6fd8", "#ffd200"],
    forest: ["#0f2a1d", "#2f6b3a", "#8fb35a", "#d8c46a", "#14301f"],
    dark: ["#14202f", "#52697c", "#2b3d50", "#1d2b3c", "#111b28"],
  };
  const list = colours[kind] ?? colours.dark;
  return svg(list.map((fill, i) => `<rect x="${(i * 64) / list.length}" width="${64 / list.length}" height="64" fill="${fill}"/>`).join(""));
}

export const COVER = svg(
  '<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#3b2a8c"/><stop offset=".55" stop-color="#d9468f"/>' +
    '<stop offset="1" stop-color="#ff9d5c"/></linearGradient></defs><rect width="64" height="64" fill="url(#s)"/>' +
    '<circle cx="45" cy="20" r="9" fill="#ffe3a3"/><path d="M0 44 18 28l14 13 9-8 23 19v12H0Z" fill="#6b2f74"/>' +
    '<path d="M0 54 22 40l24 16 18-8v16H0Z" fill="#231245"/>',
);

/** A drawn picture standing for the content of a window (`calm`: even a minimized one). */
export function shot(id: number, calm = false): string | null {
  const info = WINDOWS.find((item) => item.id === id);
  if (!info || (info.minimized && !calm)) return null;
  const line = (x: number, y: number, width: number, color: string, height = 10) =>
    `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="${height / 2}" fill="${color}"/>`;
  const frame = (background: string, bar: string, body: string) =>
    svg(`<rect width="640" height="400" fill="${background}"/><rect width="640" height="38" fill="${bar}"/>${body}`, "0 0 640 400");
  const app = info.exe.split("\\").pop()?.replace(".exe", "");
  if (app === "files") {
    const colors = ["#6f9fc4", "#d9925f", "#7fb38a", "#b08bd0", "#d0b45c", "#5fb0b7", "#c9707f", "#8c9bd6"];
    return frame(
      "#202328",
      "#2b2f36",
      colors
        .map((color, i) => {
          const x = 40 + (i % 4) * 144;
          const y = 66 + Math.floor(i / 4) * 160;
          return (
            `<rect x="${x}" y="${y}" width="128" height="104" rx="12" fill="${color}"/>` +
            `<path d="M${x} ${y + 92}l42-44 32 32 20-16 34 30v-2a12 12 0 0 1-12 12H${x + 12}a12 12 0 0 1-12-12Z" fill="#000" opacity="0.3"/>` +
            line(x + 24, y + 116, 80, "#6b7383", 10)
          );
        })
        .join(""),
    );
  }
  if (app === "editor")
    return frame(
      "#1b1f2a",
      "#242936",
      '<rect y="38" width="130" height="362" fill="#20242f"/>' +
        [0, 1, 2, 3, 4, 5].map((i) => line(18, 62 + i * 30, 90 - (i % 3) * 18, "#4a5266")).join("") +
        Array.from({ length: 13 }, (_, i) => {
          const indent = [0, 24, 48, 48, 24, 48, 72, 48, 24, 0, 24, 48, 0][i];
          const colors = ["#c792ea", "#82aaff", "#c3e88d", "#f78c6c", "#89ddff"];
          return line(160 + indent, 58 + i * 25, 90 + ((i * 53) % 170), colors[i % colors.length]);
        }).join(""),
    );
  if (app === "terminal")
    return frame(
      "#0f1115",
      "#1b1e24",
      Array.from({ length: 11 }, (_, i) => line(24, 60 + i * 28, 120 + ((i * 97) % 360), i % 4 === 0 ? "#3ddc84" : "#6b7383")).join(""),
    );
  if (app === "browser")
    return frame(
      "#f6f7f9",
      "#dfe3ea",
      line(120, 12, 400, "#fff", 14) +
        `<rect x="40" y="62" width="560" height="170" rx="14" fill="${id === 1 ? "#6f9fc4" : "#d9925f"}"/>` +
        `<path d="M40 232 190 130l110 70 90-60 210 92Z" fill="${id === 1 ? "#385b7a" : "#9c5533"}"/>` +
        [0, 1, 2].map((i) => line(40, 258 + i * 28, 520 - i * 110, "#c4cad4", 12)).join(""),
    );
  if (app === "chat")
    return frame(
      "#ffffff",
      "#e9edf3",
      [0, 1, 2, 3, 4].map((i) => `<rect x="${i % 2 ? 300 : 40}" y="${60 + i * 62}" width="${220 + ((i * 31) % 80)}" height="44" rx="22" fill="${i % 2 ? "#2f80ed" : "#e6e9ef"}"/>`).join(""),
    );
  return frame(
    "#fbfaf4",
    "#ffd257",
    Array.from({ length: 9 }, (_, i) => line(40, 66 + i * 34, 300 + ((i * 71) % 240), "#c9c3b0", 12)).join(""),
  );
}

export function weatherAnswer(url: string) {
  if (url.includes("geocoding")) return { results: [] };
  return {
    current: { temperature_2m: 18, weather_code: 2, is_day: 1 },
    daily: {
      time: ["2026-03-12", "2026-03-13", "2026-03-14", "2026-03-15", "2026-03-16", "2026-03-17"],
      weather_code: [2, 61, 3, 0, 1, 95],
      temperature_2m_max: [21, 16, 17, 22, 23, 18],
      temperature_2m_min: [11, 9, 8, 10, 12, 11],
      precipitation_probability_max: [10, 80, 20, 0, 5, 60],
    },
  };
}
