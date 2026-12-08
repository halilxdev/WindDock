import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { MouseEvent } from "react";
import type { PinnedApp, PopupRequest, WindowInfo } from "../types";
import { byOrder } from "./order";

/** One button of the apps section: an app, pinned and/or running. */
export const needsAttention = (entry: AppEntry) => entry.windows.some((window) => window.attention);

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

type AppIdentity = { aumid: string; exe: string };

const fileName = (path: string) => (path.split("\\").pop() ?? path).toLowerCase();

/**
 * Whether `entry`, known only by an AppsFolder id that is a path ("{folder id}\\App\\app.exe"),
 * designates the executable `exe`.
 */
export function refersTo(entry: AppIdentity, exe: string): boolean {
  if (entry.exe || !exe || !/\.exe$/i.test(entry.aumid)) return false;
  return /^[a-z]:\\/i.test(entry.aumid)
    ? entry.aumid.toLowerCase() === exe.toLowerCase()
    : fileName(entry.aumid) === fileName(exe);
}

/**
 * Whether two descriptions are the same app. An app pinned from the search is known by its Start
 * menu id, its windows by their executable: comparing keys alone would show it twice.
 */
export function isSameApp(a: AppIdentity, b: AppIdentity): boolean {
  const key = appKey(a.aumid, a.exe).toLowerCase();
  if (key && key === appKey(b.aumid, b.exe).toLowerCase()) return true;
  if (a.aumid && a.aumid === b.aumid) return true;
  return refersTo(a, b.exe) || refersTo(b, a.exe);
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
    let entry =
      entries.get(key) ?? [...entries.values()].find((app) => app.pinned && isSameApp(app, window));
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

  return byOrder([...entries.values()], (entry) => entry.key, order);
}

/** Click on an app: launch it, bring its window forward (cycling), or minimise it. */
export function clickApp(entry: Pick<AppEntry, "aumid" | "exe" | "windows">) {
  if (entry.windows.length === 0) {
    void invoke("launch_app", { aumid: entry.aumid, exe: entry.exe });
    return;
  }
  // A window that asks for attention is the one wanted.
  const calling = entry.windows.find((window) => window.attention);
  if (calling) {
    void invoke("activate_window", { id: calling.id, toggle: false });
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

/** Whether the app can be launched (a window of an unknown program cannot). */
export const canLaunch = (entry: AppIdentity) => Boolean(entry.exe || entry.aumid);

/** One more window of the app (an app made for a single window just comes forward). */
export function openNewWindow(entry: AppIdentity) {
  void invoke("launch_app", { aumid: entry.aumid, exe: entry.exe });
}

export function openPopup(request: PopupRequest) {
  void invoke("toggle_popup", { request });
}

/** Right click on the dock or a widget, away from the app buttons (they have their own menu). */
export function openDockMenu(event: MouseEvent<HTMLElement>) {
  if (event.defaultPrevented) return;
  event.preventDefault();
  openPopup({
    key: `dock-menu:${getCurrentWebviewWindow().label}`,
    kind: "dock-menu",
    anchor_x: event.clientX,
    width: 250,
    // Room for the themes (the menu sits at the bottom of its window, the rest stays clear).
    height: 300,
    payload: null,
  });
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
