import { useLayoutEffect, useRef } from "react";
import type { SettingsMonitor } from "../types";
import { MiniDock, useClockTime, useOpenIcons } from "./MiniDock";
import styles from "./MonitorPreview.module.css";

/** Largest size of the dock in the preview (fraction of its real size). */
const MAX_SCALE = 0.72;
/** Share of the screen width the dock may take. */
const FILL = 0.94;
/** Apps shown in a portrait preview (a narrow screen shows fewer). */
const PORTRAIT_APPS = 3;

/** The monitor of a settings page with its dock as set up: elements and their order, hidden or
 *  absent. */
export function MonitorPreview({ monitor }: { monitor: SettingsMonitor }) {
  const icons = useOpenIcons();
  const time = useClockTime();
  const screen = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const portrait = monitor.orientation === "portrait";

  // The dock shrinks to fit its screen.
  useLayoutEffect(() => {
    const frame = screen.current;
    const holder = box.current;
    if (!frame || !holder) return;
    const fit = () => {
      const width = holder.offsetWidth;
      if (width) holder.style.setProperty("--fit", String(Math.min(MAX_SCALE, (frame.clientWidth * FILL) / width)));
    };
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(frame);
    observer.observe(holder);
    return () => observer.disconnect();
  }, []);

  return (
    <div
      ref={screen}
      className={styles.screen}
      data-orientation={monitor.orientation}
      data-off={!monitor.enabled || undefined}
      data-auto-hide={monitor.auto_hide || undefined}
      // A portrait preview is only the bottom of the screen (see the styles).
      style={portrait ? undefined : { aspectRatio: `${monitor.width} / ${monitor.height}` }}
      aria-hidden="true"
      inert
    >
      <div ref={box} className={styles.dock}>
        <MiniDock
          icons={portrait ? icons.slice(0, PORTRAIT_APPS) : icons}
          time={time}
          orientation={monitor.orientation}
          elements={monitor.elements}
        />
      </div>
    </div>
  );
}
