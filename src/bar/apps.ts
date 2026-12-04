import { invoke } from "@tauri-apps/api/core";
import type { PinnedApp, PopupRequest, WindowInfo } from "../types";

/** One button of the apps section: an app, pinned and/or running. */
export interface AppEntry {
  /** Stable identity: the executable path, or the AppUserModelID for Store apps. */
  key: string;
  name: string;
  aumid: string;
  exe: string;
  iconKey: string;
  windows: WindowInfo[];
  pinned: boolean;
}

export function appKey(aumid: string, exe: string): string {
  return exe ? exe.toLowerCase() : aumid;
}

export function exeStem(exe: string): string {
  const file = exe.split("\\").pop() ?? exe;
  // "WindowsTerminal" -> "Windows Terminal"
  return file.replace(/\.exe$/i, "").replace(/([a-z])([A-Z])/g, "$1 $2");
}

/**
 * The apps of a bar: pinned apps first, then the other running apps, one entry per app
 * (its windows are grouped). `order` (app keys) then re-sorts them; unknown keys go last.
 */
export function buildApps(windows: WindowInfo[], pinned: PinnedApp[], order: string[]): AppEntry[] {
  const entries = new Map<string, AppEntry>();
  for (const app of pinned) {
    const key = appKey(app.aumid, app.exe);
    if (!entries.has(key)) {
      entries.set(key, {
        key,
        name: app.name,
        aumid: app.aumid,
        exe: app.exe,
        iconKey: `${app.aumid}\n${app.exe}\n`,
        windows: [],
        pinned: true,
      });
    }
  }
  for (const window of windows) {
    const key = appKey(window.aumid, window.exe) || `window:${window.id}`;
    let entry = entries.get(key);
    if (!entry) {
      entry = {
        key,
        name: window.exe ? exeStem(window.exe) : window.title,
        aumid: window.aumid,
        exe: window.exe,
        iconKey: window.icon_key,
        windows: [],
        pinned: false,
      };
      entries.set(key, entry);
    } else if (entry.windows.length === 0) {
      entry.iconKey = window.icon_key;
    }
    entry.windows.push(window);
  }

  const rank = (key: string) => {
    const index = order.indexOf(key);
    return index < 0 ? Number.MAX_SAFE_INTEGER : index;
  };
  return [...entries.values()]
    .map((entry, index) => ({ entry, index }))
    .sort((a, b) => rank(a.entry.key) - rank(b.entry.key) || a.index - b.index)
    .map(({ entry }) => entry);
}

/** Click on an app: launch it, bring its window forward (cycling), or minimise it. */
export function clickApp(entry: Pick<AppEntry, "aumid" | "exe" | "windows">) {
  if (entry.windows.length === 0) {
    void invoke("launch_app", { aumid: entry.aumid, exe: entry.exe });
    return;
  }
  const active = entry.windows.findIndex((window) => window.active);
  // A single active window is minimised by the backend; with several, go to the next one.
  const target =
    active < 0 || entry.windows.length === 1
      ? entry.windows[Math.max(active, 0)]
      : entry.windows[(active + 1) % entry.windows.length];
  void invoke("activate_window", { id: target.id });
}

export function openPopup(request: PopupRequest) {
  void invoke("toggle_popup", { request });
}

/** Payload of the `app-menu` popup. */
export interface AppMenuPayload {
  entry: AppEntry;
  monitorId: string;
  pinned: PinnedApp[];
  appOrder: string[];
}

/** Payload of the `apps-overflow` popup. */
export interface OverflowPayload {
  entries: AppEntry[];
}
