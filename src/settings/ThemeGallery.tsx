import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import apps from "../bar/AppsList.module.css";
import dock from "../bar/Bar.module.css";
import button from "../bar/BarButton.module.css";
import { WindowsLogo } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { WindowInfo } from "../types";
import { cx } from "../ui/cx";
import styles from "./ThemeGallery.module.css";

type Variables = Record<string, string>;

/** Icons of the miniature dock. */
const ICON_COUNT = 4;

/** The variables of every theme, read again when a theme file changes (the editor saves). */
function useThemeVariables(names: string[]) {
  const [variables, setVariables] = useState<Record<string, Variables>>({});
  const list = names.join("\n");
  useEffect(() => {
    let alive = true;
    const load = () => {
      const all = list.split("\n").map(async (name) => {
        const values = await invoke<Variables>("theme_variables", { name }).catch(() => ({}));
        return [name, values] as const;
      });
      void Promise.all(all).then((entries) => alive && setVariables(Object.fromEntries(entries)));
    };
    load();
    const unlisten = listen("ui-settings", load);
    return () => {
      alive = false;
      void unlisten.then((off) => off());
    };
  }, [list]);
  return variables;
}

/** The apps open right now, so that a theme is judged with the user's own icons. */
function useOpenIcons() {
  const [keys, setKeys] = useState<string[]>([]);
  useEffect(() => {
    void invoke<WindowInfo[]>("list_windows")
      .then((windows) => setKeys([...new Set(windows.map((window) => window.icon_key))].slice(0, ICON_COUNT)))
      .catch(() => setKeys([]));
  }, []);
  return Array.from({ length: ICON_COUNT }, (_, index) => keys[index] ?? "");
}

function MiniApp({ iconKey, active }: { iconKey: string; active: boolean }) {
  const icon = useIcon(iconKey);
  return (
    <span className={apps.app} data-running data-active={active}>
      {icon ? <img className={apps.icon} src={icon} alt="" /> : <span className={cx(apps.icon, styles.blank)} />}
    </span>
  );
}

/** A small dock drawn with the dock's own styles and the variables of one theme. */
function Miniature({ variables, icons, time }: { variables: Variables; icons: string[]; time: string }) {
  return (
    // Its variables apply to this branch alone (`[data-theme-scope]` in tokens.css).
    <div className={styles.stage} data-theme-scope style={variables as CSSProperties} aria-hidden="true" inert>
      <div className={styles.zoom}>
        <div className={cx(dock.bar, styles.dock)}>
          <div className={dock.section}>
            <div className={dock.startLogo}>
              <button type="button" className={button.button}>
                <WindowsLogo />
              </button>
            </div>
          </div>
          <div className={dock.separator} />
          <div className={apps.list}>
            {icons.map((iconKey, index) => (
              <MiniApp key={index} iconKey={iconKey} active={index === 1} />
            ))}
          </div>
          <div className={dock.separator} />
          <div className={dock.clock}>
            <span className={dock.clockTime}>{time}</span>
          </div>
        </div>
      </div>
    </div>
  );
}

/** The themes, to choose by looking: one card each, with the dock it makes, then "create". */
export function ThemeGallery({
  themes,
  readOnly,
  selected,
  onSelect,
  onCreate,
}: {
  themes: string[];
  /** The shipped ones: their names are translated. */
  readOnly: string[];
  selected: string;
  onSelect: (name: string) => void;
  onCreate: () => void;
}) {
  const { t, i18n } = useTranslation();
  const variables = useThemeVariables(themes);
  const icons = useOpenIcons();
  const time = new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit" }).format(new Date());
  return (
    <div className={styles.gallery}>
      {/* Only the themes are one choice among others: "create" is a button after them. */}
      <div className={styles.choices} role="radiogroup" aria-label={t("settings.theme")}>
        {themes.map((name, index) => {
          const label = name === "default" || readOnly.includes(name) ? t(`settings.themes.${name}`) : name;
          return (
            <div
              key={name}
              className={styles.card}
              data-selected={name === selected || undefined}
              style={{ "--index": index } as CSSProperties}
            >
              <Miniature variables={variables[name] ?? {}} icons={icons} time={time} />
              <span className={styles.name}>{label}</span>
              {/* Covers the card: the miniature holds buttons of its own, which cannot nest. */}
              <button
                type="button"
                role="radio"
                aria-checked={name === selected}
                aria-label={label}
                className={styles.pick}
                onClick={() => onSelect(name)}
              />
            </div>
          );
        })}
      </div>
      <button
        type="button"
        className={cx(styles.card, styles.create)}
        style={{ "--index": themes.length } as CSSProperties}
        onClick={onCreate}
      >
        <span className={styles.plus} aria-hidden="true">
          +
        </span>
        {t("settings.themeCreate")}
      </button>
    </div>
  );
}
