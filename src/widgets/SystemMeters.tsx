import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import type { SystemStats } from "../types";
import panel from "./WidgetPanel.module.css";
import styles from "./SystemMeters.module.css";

/** How often the figures are read, in milliseconds. */
const REFRESH_MS = 2000;
/** The first processor figure needs two readings: the second one comes sooner. */
const FIRST_MS = 400;
/** From this share on, a meter turns to the warning colour. */
const HIGH = 85;
/** Radii of the two rings, in the 40 units of the drawing. */
const OUTER = 17;
const INNER = 11;

/** The figures of the computer, read only while the dock is shown. */
function useSystemStats(visible: boolean): SystemStats | null {
  const [stats, setStats] = useState<SystemStats | null>(null);
  useEffect(() => {
    if (!visible) return;
    let alive = true;
    const read = () =>
      void invoke<SystemStats | null>("system_stats").then((next) => {
        if (!alive || !next) return;
        setStats((old) => ({ ...next, processor: next.processor ?? old?.processor ?? null }));
      });
    read();
    const first = window.setTimeout(read, FIRST_MS);
    const timer = window.setInterval(read, REFRESH_MS);
    return () => {
      alive = false;
      window.clearTimeout(first);
      window.clearInterval(timer);
    };
  }, [visible]);
  return stats;
}

function Ring({ radius, value, meter }: { radius: number; value: number | null; meter: "processor" | "memory" }) {
  const length = 2 * Math.PI * radius;
  const share = Math.min(Math.max(value ?? 0, 0), 100) / 100;
  return (
    <>
      <circle className={styles.track} cx="20" cy="20" r={radius} />
      <circle
        className={styles.value}
        data-meter={meter}
        data-high={(value ?? 0) >= HIGH || undefined}
        cx="20"
        cy="20"
        r={radius}
        strokeDasharray={`${length * share} ${length}`}
      />
    </>
  );
}

/** Processor and memory use as two rings, one inside the other. A click opens the Task Manager. */
export function SystemMeters({ visible, isClick }: { visible: boolean; isClick: (event: MouseEvent) => boolean }) {
  const { t, i18n } = useTranslation();
  const stats = useSystemStats(visible);
  const processor = stats?.processor == null ? null : Math.round(stats.processor);
  const memory = stats?.memory ?? null;
  const gigabytes = new Intl.NumberFormat(i18n.language, { maximumFractionDigits: 1 });
  const percent = (value: number | null) =>
    value === null ? t("widget.system.unknown") : t("widget.system.percent", { value });

  const title = stats
    ? t("widget.system.tooltip", {
        used: gigabytes.format(stats.memory_used_gb),
        total: gigabytes.format(stats.memory_total_gb),
      })
    : t("widget.system.open");

  return (
    <button
      type="button"
      className={panel.section}
      title={title}
      onClick={(event) => {
        if (isClick(event)) void invoke("open_task_manager");
      }}
    >
      <span className={panel.picture}>
        <svg className={styles.rings} viewBox="0 0 40 40" aria-hidden>
          <Ring radius={OUTER} value={processor} meter="processor" />
          <Ring radius={INNER} value={memory} meter="memory" />
        </svg>
      </span>
      <span className={`${panel.details} ${styles.figures}`}>
        <span className={styles.dot} data-meter="processor" />
        <span className={styles.number}>{percent(processor)}</span>
        <span className={panel.muted}>{t("widget.system.processor")}</span>
        <span className={styles.dot} data-meter="memory" />
        <span className={styles.number}>{percent(memory)}</span>
        <span className={panel.muted}>{t("widget.system.memory")}</span>
      </span>
    </button>
  );
}
