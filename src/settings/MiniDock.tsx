import { invoke } from "@tauri-apps/api/core";
import { Fragment, useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import apps from "../bar/AppsList.module.css";
import dock from "../bar/Bar.module.css";
import button from "../bar/BarButton.module.css";
import media from "../bar/MediaSection.module.css";
import { BluetoothIcon, MusicIcon, NextIcon, PlayIcon, PreviousIcon, VolumeIcon, WifiIcon, WindowsLogo } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { BarElement, Orientation, WindowInfo } from "../types";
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

/** What a miniature shows unless told otherwise. */
const ELEMENTS: BarElement[] = ["start", "windows", "clock"];

/** A button of the dock, which is what its styles target. */
function Glyph({ children, primary }: { children: ReactNode; primary?: boolean }) {
  return (
    <button type="button" className={button.button} data-primary={primary || undefined}>
      {children}
    </button>
  );
}

/**
 * A dock in small, drawn with the dock's own styles (so it is the real look), for the theme cards,
 * the welcome screen and the monitor pages. Decoration only: put it in an `inert` and
 * `aria-hidden` box.
 */
export function MiniDock({
  icons,
  time,
  orientation,
  elements = ELEMENTS,
}: {
  icons: string[];
  time: string;
  orientation?: Orientation;
  elements?: BarElement[];
}) {
  const compact = orientation === "portrait";
  const section = (element: BarElement) => {
    switch (element) {
      case "start":
        return (
          <div className={dock.section}>
            <div className={dock.startLogo}>
              <Glyph>
                <WindowsLogo />
              </Glyph>
            </div>
          </div>
        );
      case "windows":
        return (
          <div className={apps.list}>
            {icons.map((iconKey, index) => (
              <MiniApp key={index} iconKey={iconKey} active={index === 1} />
            ))}
          </div>
        );
      case "media":
        return (
          <div className={media.media} data-compact={compact || undefined}>
            <div className={media.cover}>
              <MusicIcon className={media.coverIcon} />
            </div>
            <div className={media.controls}>
              <Glyph>
                <PreviousIcon />
              </Glyph>
              <Glyph primary>
                <PlayIcon />
              </Glyph>
              <Glyph>
                <NextIcon />
              </Glyph>
            </div>
          </div>
        );
      case "system":
        return (
          <div className={dock.systemGrid} data-solo>
            <div className={dock.systemRow}>
              <Glyph>
                <WifiIcon />
              </Glyph>
              <Glyph>
                <BluetoothIcon />
              </Glyph>
              <Glyph>
                <VolumeIcon />
              </Glyph>
            </div>
          </div>
        );
      case "clock":
        return (
          <div className={dock.clock}>
            <span className={dock.clockTime}>{time}</span>
          </div>
        );
    }
  };
  return (
    <div className={styles.zoom}>
      <div className={cx(dock.bar, styles.dock)} data-orientation={orientation}>
        {elements.map((element, index) => (
          <Fragment key={element}>
            {index > 0 && <div className={dock.separator} />}
            {section(element)}
          </Fragment>
        ))}
      </div>
    </div>
  );
}
