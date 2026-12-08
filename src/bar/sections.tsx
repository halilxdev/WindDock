import { invoke } from "@tauri-apps/api/core";
import type { MouseEvent, ReactElement } from "react";
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { usePolled } from "../popup/usePolled";
import type { BatteryState, BluetoothState } from "../types";
import { BarButton } from "./BarButton";
import {
  BatteryIcon,
  BluetoothIcon,
  WarningIcon,
  VolumeIcon,
  WifiIcon,
  WindowsLogo,
} from "./icons";
import { openPopup } from "./apps";
import { DEVICE_ICONS, batteryLevel } from "./devices";
import styles from "./Bar.module.css";
import { percent } from "../i18n/format";

/** The Start button. (Searching is done by typing in the Start popup.) */
export function StartSection() {
  const { t } = useTranslation();
  return (
    <div className={styles.section}>
      <div className={styles.startLogo}>
        <BarButton label={t("bar.start")} onClick={() => invoke("open_start")}>
          <WindowsLogo />
        </BarButton>
      </div>
    </div>
  );
}

/** How often the battery levels of the connected Bluetooth devices are read (ms). */
const BATTERY_POLL_MS = 30_000;
/** How often the computer's own battery is read: soon enough to show a plugged cable (ms). */
const POWER_POLL_MS = 10_000;
/** The level under which the computer's battery turns red, off mains power (percent). */
const POWER_LOW = 20;

interface SystemItem {
  key: string;
  label: string;
  icon: ReactElement;
  onClick: (event: MouseEvent<HTMLElement>) => void;
  /** A colour from the theme (CSS variable), when the icon is not the default one. */
  color?: string;
}

/**
 * The system section. Top row: the connected Bluetooth devices (coloured by battery level),
 * when there are some. Bottom row: Wi-Fi, Bluetooth, volume, and the battery of a laptop. The
 * rows never mix; all the icons have the same size and the same gap. With no device, only the
 * buttons remain, centred and larger.
 */
export function SystemSection() {
  const { t } = useTranslation();
  const load = useCallback(() => invoke<BluetoothState>("bluetooth_state"), []);
  const [bluetooth] = usePolled(load, BATTERY_POLL_MS);
  const loadPower = useCallback(() => invoke<BatteryState | null>("battery_state"), []);
  const [battery] = usePolled(loadPower, POWER_POLL_MS);
  /** Opens a popup above the clicked button; `height` is the most it may take. */
  const panel = (kind: "volume" | "bluetooth" | "network", width: number, height: number) => (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({ key: kind, kind, anchor_x: rect.left + rect.width / 2, width, height, payload: null });
  };

  const devices: SystemItem[] = (bluetooth?.devices ?? [])
    .filter((device) => device.connected && device.battery != null)
    .map((device) => ({
      key: `device-${device.name}`,
      label: t("bar.system.device", { name: device.name, level: percent(device.battery ?? 0) }),
      icon: DEVICE_ICONS[device.kind](),
      onClick: panel("bluetooth", 300, 420),
      color: `var(--battery-${batteryLevel(device.battery ?? 0)}-color)`,
    }));
  const buttons: SystemItem[] = [
    { key: "wifi", label: t("bar.system.wifi"), icon: <WifiIcon />, onClick: panel("network", 300, 440) },
    { key: "bluetooth", label: t("bar.system.bluetooth"), icon: <BluetoothIcon />, onClick: panel("bluetooth", 300, 420) },
    { key: "volume", label: t("bar.system.volume"), icon: <VolumeIcon />, onClick: panel("volume", 280, 200) },
  ];
  // Only a computer with a battery: the Windows taskbar that showed it is hidden.
  if (battery) {
    buttons.push({
      key: "battery",
      label: t(battery.plugged ? "bar.system.plugged" : "bar.system.battery", { level: percent(battery.percent) }),
      icon: <BatteryIcon level={battery.percent / 100} plugged={battery.plugged} />,
      onClick: () => void invoke("open_target", { target: "ms-settings:powersleep" }),
      color: !battery.plugged && battery.percent <= POWER_LOW ? "var(--battery-low-color)" : undefined,
    });
  }
  const rows = devices.length > 0 ? [devices, buttons] : [buttons];

  return (
    <div className={styles.systemGrid} data-solo={devices.length === 0 || undefined}>
      {rows.map((row) => (
        <div key={row[0]?.key} className={styles.systemRow}>
          {row.map((item) => (
            <BarButton key={item.key} label={item.label} onClick={item.onClick} style={item.color ? { color: item.color } : undefined}>
              {item.icon}
            </BarButton>
          ))}
        </div>
      ))}
    </div>
  );
}

/** Warning button, shown only while `config.json` or the theme has a problem. */
export function ConfigIssueButton() {
  const { t } = useTranslation();
  const open = (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({ key: "config-issues", kind: "config-issues", anchor_x: rect.left + rect.width / 2, width: 340, height: 320, payload: null });
  };
  return (
    <div className={styles.warning}>
      <BarButton label={t("bar.configIssue")} onClick={open}>
        <WarningIcon />
      </BarButton>
    </div>
  );
}
