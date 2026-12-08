import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type MouseEvent, type ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { DriveIcon, GraphicsIcon, MemoryIcon, ProcessorIcon, TrafficIcon } from "../bar/icons";
import type { SystemMeter, SystemStats } from "../types";
import panel from "./WidgetPanel.module.css";
import styles from "./SystemMeters.module.css";

/** How often the figures are read, in milliseconds. */
const REFRESH_MS = 2000;
/** The first processor figure needs two readings: the second one comes sooner. */
const FIRST_MS = 600;
/** From this share on, a meter turns to the warning colour. */
const HIGH = 85;
/** Radii of the rings, in the 40 units of the drawing: two nested, or one each. */
const OUTER = 17;
const INNER = 11;
const SINGLE = 17.5;
/** Under this rate a figure is in kilobytes per second, above in megabytes. */
const MEGABYTE = 1_000_000;

const GLYPHS: Record<SystemMeter, () => ReactElement> = {
  processor: () => <ProcessorIcon />,
  memory: () => <MemoryIcon />,
  gpu: () => <GraphicsIcon />,
  disk: () => <DriveIcon />,
  network: () => <TrafficIcon />,
};

/** The figures of the computer, read only while the dock is shown. */
function useSystemStats(visible: boolean, meters: SystemMeter[], disk: string | null): SystemStats | null {
  const [stats, setStats] = useState<SystemStats | null>(null);
  const wanted = meters.join(",");
  useEffect(() => {
    if (!visible) return;
    let alive = true;
    const read = () =>
      void invoke<SystemStats | null>("system_stats", { meters: wanted.split(","), disk }).then((next) => {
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
  }, [visible, wanted, disk]);
  return stats;
}

/** One meter as shown: a share for its ring, a figure, a short name, a sentence for the tooltip. */
interface Figure {
  meter: SystemMeter;
  share: number | null;
  figure: string;
  name: string;
  title: string;
}

function useFigures(stats: SystemStats | null, meters: SystemMeter[], disk: string | null): Figure[] {
  const { t, i18n } = useTranslation();
  const gigabytes = new Intl.NumberFormat(i18n.language, { maximumFractionDigits: 1 });
  const rate = (bytes: number) =>
    new Intl.NumberFormat(i18n.language, {
      style: "unit",
      unit: bytes < MEGABYTE ? "kilobyte-per-second" : "megabyte-per-second",
      maximumFractionDigits: bytes < MEGABYTE ? 0 : 1,
    }).format(bytes < MEGABYTE ? bytes / 1000 : bytes / MEGABYTE);
  const percent = (value: number | null) =>
    value === null ? t("widget.system.unknown") : t("widget.system.percent", { value: Math.round(value) });

  return meters.map((meter) => {
    const missing = stats?.unavailable.includes(meter) ?? false;
    const name = meter === "disk" ? (stats?.disk?.drive ?? disk ?? t("widget.system.disk")) : t(`widget.system.${meter}`);
    const shown = (share: number | null, figure: string, title: string): Figure => ({ meter, share, figure, name, title });
    if (missing) return shown(null, t("widget.system.none"), t("widget.system.unavailable", { name }));
    switch (meter) {
      case "processor":
        return shown(
          stats?.processor ?? null,
          percent(stats?.processor ?? null),
          t("widget.system.figure", { name, value: percent(stats?.processor ?? null) }),
        );
      case "memory":
        return shown(
          stats?.memory ?? null,
          percent(stats?.memory ?? null),
          stats
            ? t("widget.system.tooltip", {
                used: gigabytes.format(stats.memory_used_gb),
                total: gigabytes.format(stats.memory_total_gb),
              })
            : name,
        );
      case "gpu":
        return shown(
          stats?.gpu ?? null,
          percent(stats?.gpu ?? null),
          t("widget.system.figure", { name, value: percent(stats?.gpu ?? null) }),
        );
      case "disk": {
        const space = stats?.disk ?? null;
        return shown(
          space?.used ?? null,
          percent(space?.used ?? null),
          space
            ? t("widget.system.diskTooltip", {
                drive: space.drive,
                used: gigabytes.format(space.used_gb),
                total: gigabytes.format(space.total_gb),
              })
            : name,
        );
      }
      case "network": {
        const traffic = stats?.network ?? null;
        return shown(
          traffic?.share ?? null,
          traffic ? rate(traffic.down) : t("widget.system.unknown"),
          traffic ? t("widget.system.networkTooltip", { down: rate(traffic.down), up: rate(traffic.up) }) : name,
        );
      }
    }
  });
}

function Ring({ radius, figure }: { radius: number; figure: Figure }) {
  const length = 2 * Math.PI * radius;
  const share = Math.min(Math.max(figure.share ?? 0, 0), 100) / 100;
  return (
    <>
      <circle className={styles.track} cx="20" cy="20" r={radius} />
      <circle
        className={styles.value}
        data-meter={figure.meter}
        // The network ring measures a rate against the link: never a warning.
        data-high={(figure.meter !== "network" && (figure.share ?? 0) >= HIGH) || undefined}
        cx="20"
        cy="20"
        r={radius}
        strokeDasharray={`${length * share} ${length}`}
      />
    </>
  );
}

/**
 * The figures chosen for this screen (processor and memory by default). Up to two: rings one
 * inside the other, with a legend. More: one ring each, its picture inside and its figure under
 * it, like the batteries. A click opens the Task Manager.
 */
export function SystemMeters({
  visible,
  meters,
  disk,
  isClick,
}: {
  visible: boolean;
  meters: SystemMeter[];
  disk: string | null;
  isClick: (event: MouseEvent) => boolean;
}) {
  const { t } = useTranslation();
  const stats = useSystemStats(visible, meters, disk);
  const figures = useFigures(stats, meters, disk);
  const title = stats ? figures.map((figure) => figure.title).join("\n") : t("widget.system.open");
  const open = (event: MouseEvent) => {
    if (isClick(event)) void invoke("open_task_manager");
  };

  if (figures.length > 2) {
    return (
      <button type="button" className={`${panel.section} ${styles.list}`} title={title} onClick={open}>
        {figures.map((figure) => (
          <span key={figure.meter} className={styles.meter} aria-label={figure.title}>
            <span className={styles.ring}>
              <svg viewBox="0 0 40 40" aria-hidden>
                <Ring radius={SINGLE} figure={figure} />
              </svg>
              <span className={styles.glyph}>{GLYPHS[figure.meter]()}</span>
            </span>
            <span className={styles.figure}>{figure.figure}</span>
          </span>
        ))}
      </button>
    );
  }

  return (
    <button type="button" className={panel.section} title={title} onClick={open}>
      <span className={panel.picture}>
        <svg className={styles.rings} viewBox="0 0 40 40" aria-hidden>
          {figures.map((figure, index) => (
            <Ring key={figure.meter} radius={index === 0 ? OUTER : INNER} figure={figure} />
          ))}
        </svg>
      </span>
      <span className={`${panel.details} ${styles.figures}`}>
        {figures.map((figure) => (
          <span key={figure.meter} className={styles.row}>
            <span className={styles.dot} data-meter={figure.meter} />
            <span className={styles.number}>{figure.figure}</span>
            <span className={panel.muted}>{figure.name}</span>
          </span>
        ))}
      </span>
    </button>
  );
}
