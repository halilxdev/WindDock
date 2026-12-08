import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import type { SettingsData, UiSettings } from "../types";
import { useThemeVariables } from "../ui/useThemeVariables";
import styles from "./ThemeSwatches.module.css";

/** One round sample per theme, in the dock's menu: a click puts it on at once. */
export function ThemeSwatches() {
  const { t } = useTranslation();
  const [data, setData] = useState<SettingsData | null>(null);
  const [current, setCurrent] = useState<string | null>(null);
  // The theme under the pointer or the keyboard: its name shows before it is chosen.
  const [pointed, setPointed] = useState<string | null>(null);
  const variables = useThemeVariables(data?.themes ?? []);

  useEffect(() => {
    let alive = true;
    // Without a readable config.json no theme can be chosen: no samples then.
    void invoke<SettingsData>("get_settings")
      .then((settings) => {
        if (!alive || !settings) return;
        setData(settings);
        setCurrent(settings.theme);
      })
      .catch(() => {});
    const unlisten = listen<UiSettings>("ui-settings", (event) => setCurrent(event.payload.theme));
    return () => {
      alive = false;
      void unlisten.then((off) => off());
    };
  }, []);

  if (!data) return null;

  const label = (name: string) =>
    name === "default" || data.read_only_themes.includes(name) ? t(`settings.themes.${name}`) : name;
  const choose = (name: string) => {
    setCurrent(name);
    void invoke("choose_theme", { name });
  };

  return (
    <div className={styles.themes}>
      <div className={styles.header}>
        <span>{t("settings.theme")}</span>
        <span className={styles.name}>{label(pointed ?? current ?? data.theme)}</span>
      </div>
      <div className={styles.swatches} role="radiogroup" aria-label={t("settings.theme")}>
        {data.themes.map((name) => (
          <button
            key={name}
            type="button"
            role="radio"
            aria-checked={name === current}
            aria-label={label(name)}
            className={styles.swatch}
            onClick={() => choose(name)}
            onPointerEnter={() => setPointed(name)}
            onPointerLeave={() => setPointed(null)}
            onFocus={() => setPointed(name)}
            onBlur={() => setPointed(null)}
          >
            {/* Its variables apply to this branch alone (`[data-theme-scope]` in tokens.css). */}
            <span className={styles.face} data-theme-scope style={variables[name] as CSSProperties} aria-hidden="true">
              <span className={styles.glass}>
                <span className={styles.plate} />
              </span>
            </span>
          </button>
        ))}
      </div>
    </div>
  );
}
