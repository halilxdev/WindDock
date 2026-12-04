import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { SearchIcon } from "../bar/icons";
import type { StartApp } from "../types";
import { LazyIcon } from "./LazyIcon";
import styles from "./Popup.module.css";

/**
 * Search: type to filter the installed apps. On its own in a popup, or `embedded` at the top of
 * the Start screen, where the results only show once something is typed (`onQueryChange` tells
 * the Start screen when to hide its windows).
 */
export function SearchMenu({
  initialQuery,
  embedded = false,
  onQueryChange,
}: {
  initialQuery: string;
  embedded?: boolean;
  onQueryChange?: (query: string) => void;
}) {
  const { t } = useTranslation();
  const [apps, setApps] = useState<StartApp[]>([]);
  const [query, setQuery] = useState(initialQuery);
  const [selected, setSelected] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);

  useEffect(() => {
    invoke<StartApp[]>("list_start_apps").then(setApps).catch(() => setApps([]));
  }, []);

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
    const needle = query.trim().toLowerCase();
    return needle ? apps.filter((app) => app.name.toLowerCase().includes(needle)) : apps;
  }, [apps, query]);

  // A new search starts on the first result.
  useEffect(() => {
    setSelected(0);
    onQueryChange?.(query);
  }, [query, onQueryChange]);
  const showList = !embedded || query.trim() !== "";

  // Keep the selected row in view while moving with the arrows.
  useEffect(() => {
    list.current?.querySelector('[data-selected]')?.scrollIntoView({ block: "nearest" });
  }, [selected, shown]);

  const launch = (app: StartApp) => {
    void invoke("launch_app", { aumid: app.aumid, exe: "" });
    void invoke("hide_popup");
  };

  return (
    <div className={embedded ? styles.embeddedSearch : styles.panel}>
      <label className={styles.searchBox}>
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
            else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
              event.preventDefault();
              const step = event.key === "ArrowDown" ? 1 : -1;
              setSelected((index) => Math.min(Math.max(index + step, 0), Math.max(shown.length - 1, 0)));
            }
          }}
        />
      </label>

      <div ref={list} className={styles.list} hidden={!showList}>
        {shown.length === 0 && apps.length > 0 && <p className={styles.note}>{t("start.empty")}</p>}
        {shown.map((app, index) => (
          <button
            key={app.aumid}
            type="button"
            tabIndex={-1}
            className={styles.appRow}
            data-selected={index === selected || undefined}
            onClick={() => launch(app)}
            onMouseMove={() => setSelected(index)}
          >
            <LazyIcon iconKey={`${app.aumid}\n\n`} />
            <span className={styles.titleText}>{app.name}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
