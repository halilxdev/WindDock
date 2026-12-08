import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { CSSProperties, MouseEvent, RefObject } from "react";
import { listen } from "@tauri-apps/api/event";
import { useTranslation } from "react-i18next";
import { CloseIcon, LockIcon, PowerIcon, RestartIcon, SettingsIcon, SignOutIcon, SleepIcon } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import { appKey, exeStem, isSameApp } from "../bar/apps";
import { byOrder, mergeOrder } from "../bar/order";
import { useGridReorder } from "./useGridReorder";
import type { AppUsage, PinnedApp, StartApp, StartPayload, WindowInfo } from "../types";
import { SearchMenu } from "./SearchMenu";
import { cx } from "../ui/cx";
import { WindowShot } from "./WindowShot";
import card from "./PreviewCard.module.css";
import glass from "../ui/Glass.module.css";
import styles from "./StartScreen.module.css";

type PowerAction = "lock" | "sleep" | "signout" | "restart" | "shutdown";

const POWER: { action: PowerAction; Icon: typeof LockIcon; confirm: boolean }[] = [
  { action: "lock", Icon: LockIcon, confirm: false },
  { action: "sleep", Icon: SleepIcon, confirm: false },
  { action: "signout", Icon: SignOutIcon, confirm: true },
  { action: "restart", Icon: RestartIcon, confirm: true },
  { action: "shutdown", Icon: PowerIcon, confirm: true },
];

const close = () => invoke("hide_popup");

/** Saves the pinned apps and the dock order. Shared by every dock: the monitor does not matter. */
const saveApps = (pinned: PinnedApp[], appOrder: string[]) =>
  invoke("set_apps", { monitorId: "", pinned, appOrder });

/** A window that is still there this long after being asked to close is asking something. */
const CLOSE_CHECK_MS = 1500;

/** How many "most used" apps are shown. */
const FREQUENT_COUNT = 8;

/** Lower-case file name of an exe path, or "". */
const exeFile = (path: string) => (/\.exe$/i.test(path) ? (path.split(/[\\/]/).pop() ?? "").toLowerCase() : "");

/** Folder of an exe path, lower case, or "". */
const exeFolder = (path: string) => (exeFile(path) ? path.toLowerCase().slice(0, path.lastIndexOf("\\")) : "");

/**
 * The Start menu entry of an app we only know by one of its windows. A helper process (the
 * "steamwebhelper.exe" that draws Steam's window) is no entry of its own: it lives in a folder
 * under the real app's, so the entry whose folder is the closest ancestor is the app.
 */
function findStartApp(apps: StartApp[], aumid: string, exe: string): StartApp | undefined {
  const file = exeFile(exe);
  const direct =
    (aumid && apps.find((app) => app.aumid === aumid)) ||
    (file && apps.find((app) => exeFile(app.exe || app.aumid) === file));
  if (direct) return direct;
  const own = exe.toLowerCase();
  let best: StartApp | undefined;
  let bestLength = 0;
  for (const app of apps) {
    const folder = exeFolder(app.exe || app.aumid);
    // Never the Windows folder: everything in it would look like part of one of its apps.
    if (!folder || /^[a-z]:\\windows(\\|$)/.test(folder) || !own.startsWith(`${folder}\\`)) continue;
    if (folder.length > bestLength) {
      best = app;
      bestLength = folder.length;
    }
  }
  return best;
}

/** Display name of an app: from the Start menu list when it is there, else from its exe. */
function appName(apps: StartApp[], aumid: string, exe: string): string {
  const hit = findStartApp(apps, aumid, exe);
  return hit ? hit.name : exe ? exeStem(exe) : aumid;
}

/**
 * Columns and tile width so that `count` tiles fill the grid box as large as possible,
 * without ever scrolling (all the windows at a glance). The tile chrome
 * (padding, title) is measured on a rendered tile; ratio and maximum come from the theme.
 */
/** How much smaller (fraction of the largest) the tiles may get to stand side by side. */
const SIDE_BY_SIDE_TOLERANCE = 0.85;

function useFitGrid(grid: RefObject<HTMLDivElement | null>, count: number) {
  const [fit, setFit] = useState({ columns: 1, width: 0 });
  useLayoutEffect(() => {
    const node = grid.current;
    if (!node || count === 0) return;
    const measure = () => {
      const style = getComputedStyle(node);
      const gap = parseFloat(style.columnGap) || 0;
      const ratio = parseFloat(style.getPropertyValue("--start-preview-ratio")) || 1;
      const max = parseFloat(style.getPropertyValue("--start-tile-max")) || Infinity;
      const tile = node.querySelector<HTMLElement>("[data-tile]");
      const preview = tile?.querySelector<HTMLElement>("[data-preview]");
      const chrome = tile && preview ? tile.offsetHeight - preview.offsetHeight : 0;
      // The title of the section sits in the box, above the tiles.
      const heading = node.querySelector<HTMLElement>("[data-heading]");
      const block = heading?.parentElement;
      const above = heading && block ? heading.offsetHeight + (parseFloat(getComputedStyle(block).rowGap) || 0) : 0;
      const box = node.getBoundingClientRect();
      const width = box.width;
      const height = box.height - above;
      const layouts = [];
      for (let columns = 1; columns <= count; columns++) {
        const rows = Math.ceil(count / columns);
        const byWidth = (width - gap * (columns - 1)) / columns;
        const byHeight = ((height - gap * (rows - 1)) / rows - chrome) * ratio;
        layouts.push({ columns, width: Math.min(byWidth, byHeight, max) });
      }
      // Among the layouts whose tiles are nearly as large as the largest possible (often all of
      // them reach the theme maximum, and one column would then win): the fullest last row (no
      // tile left alone on a row of its own), then side by side, the most columns.
      const largest = Math.max(...layouts.map((layout) => layout.width));
      const empty = (columns: number) => Math.ceil(count / columns) * columns - count;
      const best =
        layouts
          .filter((layout) => layout.width >= largest * SIDE_BY_SIDE_TOLERANCE)
          .sort((a, b) => empty(a.columns) - empty(b.columns) || b.columns - a.columns)[0] ?? layouts[0];
      const next = { columns: best.columns, width: Math.max(Math.floor(best.width), 0) };
      setFit((current) => (current.columns === next.columns && current.width === next.width ? current : next));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, [grid, count]);
  return fit;
}

/** A pinned or frequently used app: its icon and name; opens its window, or launches it. */
function AppShortcut({
  name,
  aumid,
  exe,
  windows,
  drag,
}: {
  name: string;
  aumid: string;
  exe: string;
  windows: WindowInfo[];
  /** Reordering by drag and drop (pinned apps only). */
  drag?: ReturnType<ReturnType<typeof useGridReorder>["bind"]>;
}) {
  const icon = useIcon(`${aumid}\n${exe}\n`);
  const open = () => {
    const window = windows.find((info) => isSameApp({ aumid, exe }, info));
    const done = window
      ? invoke("activate_window", { id: window.id, toggle: false })
      : invoke("launch_app", { aumid, exe });
    void done.finally(close);
  };
  return (
    <button type="button" className={styles.shortcut} title={name} onClick={open} {...drag}>
      {icon ? <img className={styles.shortcutIcon} src={icon} alt="" draggable={false} /> : <span className={styles.shortcutIcon} />}
      <span className={styles.shortcutName}>{name}</span>
    </button>
  );
}

/**
 * One open window: its picture, icon, title and a close button.
 */
function WindowTile({
  index,
  window: info,
  tabs,
  onClose,
}: {
  /** Place in the grid: the tiles come in one after the other. */
  index: number;
  window: WindowInfo;
  /** Number of tabs, when the window has a tab strip. */
  tabs: number | undefined;
  onClose: (id: number) => void;
}) {
  const { t } = useTranslation();
  const icon = useIcon(info.icon_key);
  return (
    <div className={cx(card.holder, styles.tileHolder)} style={{ "--index": index } as CSSProperties}>
      <button
        type="button"
        className={cx(card.card, styles.tile)}
        data-tile
        data-solid={info.minimized || undefined}
        data-active={info.active || undefined}
        data-attention={info.attention || undefined}
        title={info.title}
        onClick={() => {
          void invoke("activate_window", { id: info.id, toggle: false }).finally(close);
        }}
      >
        {/* A minimised window has nothing to show: its icon stands in for the preview. */}
        <div className={cx(card.screen, styles.preview)} data-preview>
          {info.minimized ? (
            <div className={styles.minimized}>
              {icon && <img className={styles.bigIcon} src={icon} alt="" draggable={false} />}
            </div>
          ) : (
            <WindowShot id={info.id} />
          )}
          {/* One tab says nothing more than the window itself. */}
          {tabs !== undefined && tabs > 1 && (
            <span className={styles.tabCount}>{t("start.tabs", { count: tabs })}</span>
          )}
        </div>
        <div className={styles.tileFooter}>
          {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
          <span className={styles.tileTitle}>{info.title}</span>
        </div>
      </button>
      <button
        type="button"
        className={cx(card.close, styles.closeWindow)}
        title={t("menu.close")}
        aria-label={t("menu.close")}
        onClick={() => onClose(info.id)}
      >
        <CloseIcon />
      </button>
    </div>
  );
}

/**
 * The Start screen: full screen over one monitor, the blurred desktop behind, its parts in the
 * glass of the dock. At the top, the search (typing filters the apps and hides the rest) between
 * WindDock's actions and the power ones; the open windows with live previews in the middle
 * (sized to fit them all); the pinned and most used apps on one shelf above the dock. A click on
 * the empty background closes it.
 */
export function StartScreen({ payload }: { payload: StartPayload | null }) {
  const { t } = useTranslation();
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [searching, setSearching] = useState(false);
  // The destructive action waiting for a second click.
  const [pending, setPending] = useState<PowerAction | null>(null);
  const grid = useRef<HTMLDivElement>(null);
  const [apps, setApps] = useState<StartApp[]>([]);
  // Null until read: the first-start hint must not flash while it loads.
  const [usage, setUsage] = useState<AppUsage[] | null>(null);
  const fit = useFitGrid(grid, windows.length);
  // Tab counts by window id, read in the background (UI Automation, `tabs.rs`).
  const [tabs, setTabs] = useState<Record<number, number>>({});
  const asked = useRef(new Set<number>());

  useEffect(() => {
    invoke<WindowInfo[]>("list_windows").then(setWindows).catch(() => setWindows([]));
    invoke<StartApp[]>("list_start_apps").then(setApps).catch(() => setApps([]));
    invoke<AppUsage[]>("frequent_apps", { limit: FREQUENT_COUNT * 2 })
      .then(setUsage)
      .catch(() => setUsage([]));
    // Live: a window that opens or closes meanwhile shows up here too.
    const unlisten = listen<WindowInfo[]>("windows-changed", (event) => setWindows(event.payload));
    return () => {
      void unlisten.then((off) => off());
    };
  }, []);

  useEffect(() => {
    for (const info of windows) {
      if (asked.current.has(info.id)) continue;
      asked.current.add(info.id);
      void invoke<number | null>("window_tabs", { id: info.id }).then((count) => {
        if (count) setTabs((current) => ({ ...current, [info.id]: count }));
      });
    }
  }, [windows]);

  /**
   * Asks a window to close and drops its tile at once. If it is still there a moment later,
   * it is asking something (save the document?): show it, the Start screen would hide it.
   */
  const closeWindow = useCallback((id: number) => {
    setWindows((list) => list.filter((info) => info.id !== id));
    void invoke("close_window", { id });
    globalThis.setTimeout(() => {
      void invoke<WindowInfo[]>("list_windows").then((list) => {
        if (list.some((info) => info.id === id)) {
          void invoke("activate_window", { id, toggle: false }).finally(close);
        }
      });
    }, CLOSE_CHECK_MS);
  }, []);

  // Kept here: the payload is only read when the screen opens, pinning changes it meanwhile.
  const [pinned, setPinned] = useState(payload?.pinned ?? []);
  const [order, setOrder] = useState(payload?.app_order ?? []);
  // The most used apps that are not pinned already. Each is shown as its Start menu entry when
  // there is one (name, icon, launch), and two windows of the same app make one button.
  const frequent = useMemo(() => {
    const seen = new Set(pinned.map((app) => appKey(app.aumid, app.exe)));
    const shown: { name: string; aumid: string; exe: string }[] = [];
    for (const used of usage ?? []) {
      const start = findStartApp(apps, used.aumid, used.exe);
      const aumid = start ? start.aumid : used.aumid;
      const exe = start ? start.exe : used.exe;
      const key = appKey(aumid, exe);
      if (seen.has(key) || seen.has(appKey(used.aumid, used.exe))) continue;
      if (pinned.some((app) => isSameApp(app, { aumid, exe }))) continue;
      seen.add(key);
      shown.push({ name: start ? start.name : appName(apps, used.aumid, used.exe), aumid, exe });
    }
    return shown.slice(0, FREQUENT_COUNT);
  }, [pinned, usage, apps]);

  const togglePin = (app: StartApp) => {
    const others = pinned.filter((other) => !isSameApp(other, app));
    const next =
      others.length < pinned.length ? others : [...pinned, { aumid: app.aumid, exe: app.exe, name: app.name }];
    void saveApps(next, order).then(() => setPinned(next));
  };

  // The pinned apps in the order of the dock: dragging them here reorders the docks too.
  const pinnedKeys = byOrder(pinned, (app) => appKey(app.aumid, app.exe), order).map((app) =>
    appKey(app.aumid, app.exe),
  );
  const reorder = useGridReorder(pinnedKeys, (keys) => {
    const next = mergeOrder(order, keys);
    // At once, so that the dropped app stays where it was put.
    setOrder(next);
    void saveApps(pinned, next).catch(() => setOrder(order));
  });

  const onQueryChange = useCallback((query: string) => setSearching(query.trim() !== ""), []);

  const power = (action: PowerAction, needsConfirm: boolean) => {
    if (needsConfirm && pending !== action) {
      setPending(action);
      return;
    }
    void invoke("power_action", { action });
    void close();
  };

  /** Closes on a click that lands on the background itself, not on something in it. */
  const dismiss = (event: MouseEvent<HTMLElement>) => {
    if (event.target === event.currentTarget) void close();
  };

  const firstStart = usage !== null && pinned.length === 0 && frequent.length === 0;

  return (
    <div
      className={styles.screen}
      // The dock shows over the bottom of this screen.
      style={{ "--start-dock-space": `${payload?.dock_space ?? 0}px` } as CSSProperties}
      // No window open: the shelf comes to the middle.
      data-calm={(windows.length === 0 && !searching) || undefined}
      onClick={dismiss}
    >
      <header className={styles.top} onClick={dismiss}>
        <nav className={cx(glass.glass, glass.sweep, styles.pill, styles.places)}>
          <button
            type="button"
            className={styles.action}
            title={t("start.options")}
            aria-label={t("start.options")}
            onClick={() => {
              void invoke("open_settings");
              void close();
            }}
          >
            <SettingsIcon />
          </button>
          <button
            type="button"
            className={styles.textAction}
            onClick={() => {
              void invoke("open_target", { target: "ms-settings:" });
              void close();
            }}
          >
            {t("start.windowsSettings")}
          </button>
          <span className={styles.divider} />
          <button type="button" className={styles.textAction} data-quiet onClick={() => invoke("quit_app")}>
            {t("start.quit")}
          </button>
        </nav>

        <div className={styles.search}>
          <SearchMenu
            initialQuery=""
            embedded
            onQueryChange={onQueryChange}
            apps={apps}
            pinned={pinned}
            onTogglePin={togglePin}
          />
        </div>

        <nav className={cx(glass.glass, glass.sweep, styles.pill, styles.power)}>
          {POWER.map(({ action, Icon, confirm }) => (
            <button
              key={action}
              type="button"
              className={styles.action}
              data-armed={pending === action || undefined}
              aria-label={t(`start.${action}`)}
              title={pending === action ? t("start.confirm", { action: t(`start.${action}`) }) : t(`start.${action}`)}
              onClick={() => power(action, confirm)}
            >
              <Icon />
              {/* A second click is needed: the button says what it will do. */}
              {pending === action && (
                <span className={styles.armed}>{t("start.armed", { action: t(`start.${action}`) })}</span>
              )}
            </button>
          ))}
        </nav>
      </header>

      <section className={styles.windows} onClick={dismiss} hidden={searching || windows.length === 0}>
        <div
          ref={grid}
          className={styles.grid}
          style={{ "--fit-columns": fit.columns, "--fit-width": `${fit.width}px` } as CSSProperties}
          onClick={dismiss}
        >
          <div className={styles.block}>
            <h2 className={styles.sectionTitle} data-heading>
              {t("start.openWindows")}
            </h2>
            <div className={styles.rows} onClick={dismiss}>
              {windows.map((info, index) => (
                <WindowTile
                  key={info.id}
                  index={index}
                  window={info}
                  tabs={tabs[info.id]}
                  onClose={closeWindow}
                />
              ))}
            </div>
          </div>
        </div>
      </section>

      <section className={styles.apps} onClick={dismiss} hidden={searching || usage === null}>
        <div className={cx(glass.glass, glass.sweep, styles.shelf)}>
        {/* A first start: nothing to show yet, so say how to get something here. */}
        {firstStart && (
          <div className={styles.appGroup}>
            <h2 className={styles.sectionTitle}>{t("start.pinned")}</h2>
            <p className={styles.empty}>{t("start.pinHint")}</p>
          </div>
        )}
        {pinned.length > 0 && (
          <div className={styles.appGroup}>
            <h2 className={styles.sectionTitle}>{t("start.pinned")}</h2>
            <div ref={reorder.container} className={styles.shortcuts}>
              {pinned.map((app) => (
                <AppShortcut
                  key={appKey(app.aumid, app.exe)}
                  name={app.name || appName(apps, app.aumid, app.exe)}
                  aumid={app.aumid}
                  exe={app.exe}
                  windows={windows}
                  drag={reorder.bind(appKey(app.aumid, app.exe))}
                />
              ))}
            </div>
          </div>
        )}
        {frequent.length > 0 && (
          <div className={styles.appGroup}>
            <h2 className={styles.sectionTitle}>{t("start.frequent")}</h2>
            <div className={styles.shortcuts}>
              {frequent.map((app) => (
                <AppShortcut
                  key={appKey(app.aumid, app.exe)}
                  name={app.name}
                  aumid={app.aumid}
                  exe={app.exe}
                  windows={windows}
                />
              ))}
            </div>
          </div>
        )}
        </div>
      </section>
    </div>
  );
}
