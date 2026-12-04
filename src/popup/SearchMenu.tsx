import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { SearchIcon } from "../bar/icons";
import type { StartApp } from "../types";
import { LazyIcon } from "./LazyIcon";
import styles from "./Popup.module.css";

/** Search: type to filter the installed apps. Opened from the Search button, or by typing in the Start popup. */
export function SearchMenu({ initialQuery }: { initialQuery: string }) {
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
  useEffect(() => setSelected(0), [query]);

  // Keep the selected row in view while moving with the arrows.
  useEffect(() => {
    list.current?.querySelector('[data-selected]')?.scrollIntoView({ block: "nearest" });
  }, [selected, shown]);

  const launch = (app: StartApp) => {
    void invoke("launch_app", { aumid: app.aumid, exe: "" });
    void invoke("hide_popup");
  };

  return (
    <div className={styles.panel}>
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

      <div ref={list} className={styles.list}>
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
