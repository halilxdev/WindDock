import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { isSameApp } from "../bar/apps";
import { PinIcon, SearchIcon, SettingsIcon } from "../bar/icons";
import type { PinnedApp, StartApp } from "../types";
import { cx } from "../ui/cx";
import glass from "../ui/Glass.module.css";
import { LazyIcon } from "./LazyIcon";
import styles from "./Popup.module.css";
import { findSettingsPages, fold, type SettingsPage } from "./settingsSearch";

/**
 * How well `app` matches `needle` (folded), lower is better, null if not at all. Like Windows
 * search: the name, its words, its initials ("gcc" -> GIGABYTE Control Center) and the name of
 * its executable (`LaunchGCC.exe`).
 */
function matchRank(app: StartApp, needle: string): number | null {
  const name = fold(app.name);
  const words = name.split(/[\s\-_.()]+/).filter(Boolean);
  const initials = words.map((word) => word[0]).join("");
  const path = app.exe || app.aumid;
  const exe = /\.exe$/i.test(path) ? fold(path.split(/[\\/]/).pop() ?? "").replace(/\.exe$/, "") : "";
  if (name.startsWith(needle)) return 0;
  if (words.some((word) => word.startsWith(needle))) return 1;
  if (initials.startsWith(needle)) return 2;
  if (exe && (exe.startsWith(needle) || exe.includes(needle))) return 3;
  if (name.includes(needle)) return 4;
  return null;
}

/**
 * Search: type to filter the installed apps and find pages of Windows Settings. On its own in a
 * popup, or `embedded` at the top of the Start screen, where the results only show once something
 * is typed (`onQueryChange` tells the Start screen when to hide its windows). With
 * `onTogglePin`, each app found can be pinned.
 */
export function SearchMenu({
  initialQuery,
  embedded = false,
  onQueryChange,
  apps: givenApps,
  pinned = [],
  onTogglePin,
}: {
  initialQuery: string;
  embedded?: boolean;
  onQueryChange?: (query: string) => void;
  /** The installed apps, when the parent already has them. */
  apps?: StartApp[];
  pinned?: PinnedApp[];
  onTogglePin?: (app: StartApp) => void;
}) {
  const { t } = useTranslation();
  const [loadedApps, setApps] = useState<StartApp[]>([]);
  const apps = givenApps ?? loadedApps;
  const [query, setQuery] = useState(initialQuery);
  const [selected, setSelected] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (givenApps) return;
    invoke<StartApp[]>("list_start_apps").then(setApps).catch(() => setApps([]));
  }, [givenApps]);

  // The window gets the keyboard a moment after it opens: take the focus whenever it does,
  // with the cursor after the text that was already typed.
  useEffect(() => {
    const focus = () => {
      const field = input.current;
      if (!field) return;
      field.focus();
      field.setSelectionRange(field.value.length, field.value.length);
    };
    focus();
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  }, []);

  const shown = useMemo(() => {
    const needle = fold(query.trim());
    if (!needle) return apps;
    // Best matches first; the A to Z order stays within a rank (stable sort).
    return apps
      .map((app) => ({ app, rank: matchRank(app, needle) }))
      .filter((hit): hit is { app: StartApp; rank: number } => hit.rank !== null)
      .sort((a, b) => a.rank - b.rank)
      .map((hit) => hit.app);
  }, [apps, query]);
  // Listed after the apps; the arrows go through both.
  const pages = useMemo(() => findSettingsPages(query, t), [query, t]);
  const count = shown.length + pages.length;

  // A new search starts on the first result.
  useEffect(() => {
    setSelected(0);
    onQueryChange?.(query);
  }, [query, onQueryChange]);
  const showList = !embedded || query.trim() !== "";

  // Keep the selected row in view while moving with the arrows.
  useEffect(() => {
    list.current?.querySelector('[data-selected]')?.scrollIntoView({ block: "nearest" });
  }, [selected, shown, pages]);

  const launch = (app: StartApp) => {
    void invoke("launch_app", { aumid: app.aumid, exe: app.exe });
    void invoke("hide_popup");
  };
  const openPage = (page: SettingsPage) => {
    void invoke("open_target", { target: page.target });
    void invoke("hide_popup");
  };

  return (
    <div className={embedded ? styles.embeddedSearch : styles.panel}>
      {/* On the Start screen, the field and the results are pieces of the dock's glass. */}
      <label className={cx(styles.searchBox, embedded && glass.glass, embedded && glass.sweep)}>
        <SearchIcon className={styles.rowGlyph} />
        <input
          ref={input}
          className={styles.searchInput}
          value={query}
          placeholder={t("start.search")}
          aria-label={t("start.search")}
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && shown[selected]) launch(shown[selected]);
            else if (event.key === "Enter" && pages[selected - shown.length]) openPage(pages[selected - shown.length]);
            else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
              event.preventDefault();
              const step = event.key === "ArrowDown" ? 1 : -1;
              setSelected((index) => Math.min(Math.max(index + step, 0), Math.max(count - 1, 0)));
            }
          }}
        />
      </label>

      <div ref={list} className={cx(styles.list, embedded && glass.glass)} hidden={!showList}>
        {count === 0 && apps.length > 0 && <p className={styles.note}>{t("start.empty")}</p>}
        {shown.map((app, index) => {
          const isPinned = pinned.some((other) => isSameApp(other, app));
          const pinLabel = isPinned ? t("menu.unpin") : t("menu.pin");
          return (
            <div key={app.aumid || app.exe} className={styles.appItem} onMouseMove={() => setSelected(index)}>
              <button
                type="button"
                tabIndex={-1}
                className={styles.appRow}
                data-selected={index === selected || undefined}
                onClick={() => launch(app)}
              >
                <LazyIcon iconKey={`${app.aumid}\n${app.exe}\n`} />
                <span className={styles.titleText}>{app.name}</span>
              </button>
              {onTogglePin && (
                <button
                  type="button"
                  tabIndex={-1}
                  className={styles.pinButton}
                  data-pinned={isPinned || undefined}
                  data-selected={index === selected || undefined}
                  title={pinLabel}
                  aria-label={pinLabel}
                  aria-pressed={isPinned}
                  // The keyboard stays in the search field.
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => onTogglePin(app)}
                >
                  <PinIcon />
                </button>
              )}
            </div>
          );
        })}
        {pages.length > 0 && <p className={styles.group}>{t("start.windowsSettings")}</p>}
        {pages.map((page, index) => (
          <button
            key={page.id}
            type="button"
            tabIndex={-1}
            className={styles.appRow}
            data-selected={shown.length + index === selected || undefined}
            onMouseMove={() => setSelected(shown.length + index)}
            onClick={() => openPage(page)}
          >
            <span className={styles.pageIcon}>
              <SettingsIcon />
            </span>
            <span className={styles.titleText}>{page.name}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
