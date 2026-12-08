import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, type MouseEvent, type ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { openPopup } from "../bar/apps";
import { batteryLevel, DEVICE_ICONS } from "../bar/devices";
import { BatteryIcon, BluetoothIcon } from "../bar/icons";
import { percent } from "../i18n/format";
import { usePolled } from "../popup/usePolled";
import type { BatteryState, BluetoothState } from "../types";
import panel from "./WidgetPanel.module.css";
import styles from "./Batteries.module.css";

/** How often the devices and the computer are asked for their charge (ms), as on the dock. */
const DEVICES_MS = 30_000;
const POWER_MS = 10_000;
/** The most rings the widget shows: past it, the emptiest ones. */
const MOST = 4;
/** Radius of a ring, in the 40 units of the drawing. */
const RADIUS = 17.5;

interface Charge {
  key: string;
  label: string;
  level: number;
  plugged: boolean;
  glyph: ReactElement;
}

/** The charges to show: the computer's battery first, then the connected devices that tell. */
function useCharges(): Charge[] | null {
  const { t } = useTranslation();
  const loadDevices = useCallback(() => invoke<BluetoothState>("bluetooth_state"), []);
  const [bluetooth, refresh] = usePolled(loadDevices, DEVICES_MS);
  // Boxed: a computer without a battery answers `null`, which must not read "not yet".
  const loadPower = useCallback(async () => ({ battery: await invoke<BatteryState | null>("battery_state") }), []);
  const [power] = usePolled(loadPower, POWER_MS);

  useEffect(() => {
    const unlisten = listen("radios-changed", () => void refresh());
    return () => void unlisten.then((off) => off());
  }, [refresh]);

  if (!bluetooth && !power) return null;

  const charges: Charge[] = (bluetooth?.devices ?? [])
    .filter((device) => device.connected && device.battery != null)
    .map((device) => ({
      key: `device-${device.name}`,
      label: t("bar.system.device", { name: device.name, level: percent(device.battery ?? 0) }),
      level: device.battery ?? 0,
      plugged: false,
      glyph: DEVICE_ICONS[device.kind](),
    }));
  const battery = power?.battery;
  if (battery) {
    charges.unshift({
      key: "computer",
      label: t("bar.system.battery", { level: percent(battery.percent) }),
      level: battery.percent,
      plugged: battery.plugged,
      // The picture takes a share (0 to 1), as in the dock.
      glyph: <BatteryIcon level={battery.percent / 100} plugged={battery.plugged} />,
    });
  }
  if (charges.length <= MOST) return charges;
  const shown = new Set([...charges].sort((a, b) => a.level - b.level).slice(0, MOST));
  return charges.filter((charge) => shown.has(charge));
}

/** One ring per battery, with the picture of what it powers. A click opens the Bluetooth panel. */
export function Batteries({ isClick }: { isClick: (event: MouseEvent) => boolean }) {
  const { t } = useTranslation();
  const charges = useCharges();
  const length = 2 * Math.PI * RADIUS;

  const open = (event: MouseEvent<HTMLElement>) => {
    if (!isClick(event)) return;
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({
      key: "bluetooth",
      kind: "bluetooth",
      anchor_x: rect.left + rect.width / 2,
      width: 300,
      height: 420,
      payload: null,
    });
  };

  if (!charges?.length) {
    return (
      <button type="button" className={panel.section} onClick={open}>
        <span className={`${panel.picture} ${styles.empty}`}>
          <BluetoothIcon className={styles.emptyGlyph} />
        </span>
        <span className={panel.details}>
          <span>{t("widget.batteries.title")}</span>
          <span className={panel.muted}>{charges ? t("widget.batteries.none") : t("widget.system.unknown")}</span>
        </span>
      </button>
    );
  }

  return (
    <button type="button" className={`${panel.section} ${styles.list}`} onClick={open}>
      {charges.map((charge) => (
        <span key={charge.key} className={styles.charge} title={charge.label} aria-label={charge.label}>
          <span className={styles.ring} data-level={charge.plugged ? "good" : batteryLevel(charge.level)}>
            <svg viewBox="0 0 40 40" aria-hidden>
              <circle className={styles.track} cx="20" cy="20" r={RADIUS} />
              <circle
                className={styles.value}
                cx="20"
                cy="20"
                r={RADIUS}
                strokeDasharray={`${(length * Math.min(Math.max(charge.level, 0), 100)) / 100} ${length}`}
              />
            </svg>
            <span className={styles.glyph}>{charge.glyph}</span>
          </span>
          <span className={styles.figure}>{percent(charge.level)}</span>
        </span>
      ))}
    </button>
  );
}
