import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import apps from "../bar/AppsList.module.css";
import dock from "../bar/Bar.module.css";
import button from "../bar/BarButton.module.css";
import { WindowsLogo } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { Orientation, WindowInfo } from "../types";
import { cx } from "../ui/cx";
import styles from "./MiniDock.module.css";

/** Apps of a miniature dock. */
const ICON_COUNT = 4;

/** Icons of the apps open right now, so that a look is judged with the user's own apps. */
export function useOpenIcons(): string[] {
  const [keys, setKeys] = useState<string[]>([]);
  useEffect(() => {
    void invoke<WindowInfo[]>("list_windows")
      .then((windows) => setKeys([...new Set(windows.map((window) => window.icon_key))].slice(0, ICON_COUNT)))
      .catch(() => setKeys([]));
  }, []);
  return Array.from({ length: ICON_COUNT }, (_, index) => keys[index] ?? "");
}

/** The time of day, as the dock writes it (read once: a miniature need not tick). */
export function useClockTime(): string {
  const { i18n } = useTranslation();
  return new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit" }).format(new Date());
}

function MiniApp({ iconKey, active }: { iconKey: string; active: boolean }) {
  const icon = useIcon(iconKey);
  return (
    <span className={apps.app} data-running data-active={active}>
      {icon ? <img className={apps.icon} src={icon} alt="" /> : <span className={cx(apps.icon, styles.blank)} />}
    </span>
  );
}

/**
 * A dock in small, drawn with the dock's own styles (so it is the real look), for the theme cards
 * and the welcome screen. Decoration only: put it in an `inert` and `aria-hidden` box.
 */
export function MiniDock({ icons, time, orientation }: { icons: string[]; time: string; orientation?: Orientation }) {
  return (
    <div className={styles.zoom}>
      <div className={cx(dock.bar, styles.dock)} data-orientation={orientation}>
        <div className={dock.section}>
          <div className={dock.startLogo}>
            {/* A button, as in the dock: that is what the Start tile styles. */}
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
  );
}
