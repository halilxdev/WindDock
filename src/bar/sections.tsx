import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { MouseEvent, ReactElement, WheelEvent } from "react";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePolled } from "../popup/usePolled";
import type { ActiveConnection, BatteryState, BluetoothState, VolumeState } from "../types";
import { useWheelSteps } from "../ui/useWheelSteps";
import { showLabel } from "./useHoverPreview";
import { BarButton } from "./BarButton";
import {
  BatteryIcon,
  BluetoothIcon,
  EthernetIcon,
  MuteIcon,
  OfflineIcon,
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
/** How often the volume is re-read: the media keys change it without telling us (ms). */
const VOLUME_POLL_MS = 2_000;
/** Wheel travel for one volume point, as in the volume panel. */
const VOLUME_WHEEL_UNIT = 50;
/** How often the connection in use is read (ms). */
const LINK_POLL_MS = 10_000;
/** The time a connection takes to settle after a change (ms). */
const LINK_SETTLE_MS = 3_000;
/** How often the computer's own battery is read: soon enough to show a plugged cable (ms). */
const POWER_POLL_MS = 10_000;
/** The level under which the computer's battery turns red, off mains power (percent). */
const POWER_LOW = 20;

/** The volume of the default device, kept up to date; null without one. */
function useVolume() {
  const [volume, setVolume] = useState<VolumeState | null>(null);
  // The same state is kept, so that a read that changes nothing renders nothing.
  const update = useCallback(
    (next: VolumeState) =>
      setVolume((old) => (old && old.level === next.level && old.muted === next.muted ? old : next)),
    [],
  );
  useEffect(() => {
    const read = () => invoke<VolumeState>("get_volume").then(update).catch(() => setVolume(null));
    void read();
    const timer = setInterval(read, VOLUME_POLL_MS);
    const unlisten = listen<VolumeState>("volume-changed", (event) => update(event.payload));
    return () => {
      clearInterval(timer);
      void unlisten.then((off) => off());
    };
  }, [update]);
  return [volume, update] as const;
}

interface SystemItem {
  key: string;
  label: string;
  icon: ReactElement;
  onClick: (event: MouseEvent<HTMLElement>) => void;
  onWheel?: (event: WheelEvent<HTMLElement>) => void;
  /** A colour from the theme (CSS variable), when the icon is not the default one. */
  color?: string;
}

/**
 * The system section. Top row: the connected Bluetooth devices (coloured by battery level),
 * when there are some. Bottom row: Wi-Fi, Bluetooth, volume, and the battery of a laptop. The
 * rows never mix; all the icons have the same size and the same gap. With no device, only the
 * buttons remain, centred and larger. `devices` off: the widget Batteries shows them instead.
 */
export function SystemSection({ devices: withDevices = true }: { devices?: boolean }) {
  const { t } = useTranslation();
  const load = useCallback(() => invoke<BluetoothState>("bluetooth_state"), []);
  const [bluetooth, refreshBluetooth] = usePolled(load, BATTERY_POLL_MS);
  const loadLink = useCallback(() => invoke<ActiveConnection | null>("network_link"), []);
  // Boxed: `null` (offline) must not look like "not read yet".
  const loadBoxedLink = useCallback(async () => ({ link: await loadLink() }), [loadLink]);
  const [network, refreshNetwork] = usePolled(loadBoxedLink, LINK_POLL_MS);
  // A toggle in our panels shows at once; the connection takes a few seconds to follow.
  useEffect(() => {
    let later: ReturnType<typeof setTimeout> | undefined;
    const unlisten = listen("radios-changed", () => {
      void refreshBluetooth();
      void refreshNetwork();
      clearTimeout(later);
      later = setTimeout(refreshNetwork, LINK_SETTLE_MS);
    });
    return () => {
      clearTimeout(later);
      void unlisten.then((off) => off());
    };
  }, [refreshBluetooth, refreshNetwork]);
  const loadPower = useCallback(() => invoke<BatteryState | null>("battery_state"), []);
  const [battery] = usePolled(loadPower, POWER_POLL_MS);
  /** Opens a popup above the clicked button; `height` is the most it may take. */
  const panel = (kind: "volume" | "bluetooth" | "network", width: number, height: number) => (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({ key: kind, kind, anchor_x: rect.left + rect.width / 2, width, height, payload: null });
  };

  const devices: SystemItem[] = (withDevices ? (bluetooth?.devices ?? []) : [])
    .filter((device) => device.connected && device.battery != null)
    .map((device) => ({
      key: `device-${device.name}`,
      label: t("bar.system.device", { name: device.name, level: percent(device.battery ?? 0) }),
      icon: DEVICE_ICONS[device.kind](),
      onClick: panel("bluetooth", 300, 420),
      color: `var(--battery-${batteryLevel(device.battery ?? 0)}-color)`,
    }));
  // The volume button shows the level, and the wheel turns it, as on the Windows taskbar.
  const [volume, setVolume] = useVolume();
  const wheel = useWheelSteps(VOLUME_WHEEL_UNIT);
  const level = !volume || volume.muted ? 0 : volume.level;
  const turnVolume = (event: WheelEvent<HTMLElement>) => {
    if (!volume) return;
    const next = Math.min(100, Math.max(0, level - wheel(event)));
    // Unchanged at an end: turning down a muted device must not set its level to 0.
    if (next === level) return;
    setVolume({ level: next, muted: false });
    void invoke("set_volume", { level: next });
    showLabel(event.currentTarget, "volume", percent(next));
  };
  const sound = !volume
    ? { label: t("bar.system.volume"), icon: <VolumeIcon /> }
    : volume.muted || volume.level === 0
      ? { label: t("bar.system.muted"), icon: <MuteIcon /> }
      : { label: t("bar.system.volumeLevel", { level: percent(level) }), icon: <VolumeIcon level={level} /> };

  // The network button shows what the computer is connected with.
  const link = network?.link;
  const net =
    network === null
      ? { label: t("bar.system.wifi"), icon: <WifiIcon /> }
      : !link
        ? { label: t("bar.system.offline"), icon: <OfflineIcon /> }
        : link.kind === "ethernet"
          ? { label: t("bar.system.ethernet", { name: link.name }), icon: <EthernetIcon /> }
          : { label: t("bar.system.network", { name: link.name }), icon: <WifiIcon bars={link.signal ?? 4} /> };
  const buttons: SystemItem[] = [
    { key: "wifi", ...net, onClick: panel("network", 300, 440) },
    {
      key: "bluetooth",
      label: t("bar.system.bluetooth"),
      // Faded while switched off.
      icon: <BluetoothIcon opacity={bluetooth?.on === false ? 0.35 : 1} />,
      onClick: panel("bluetooth", 300, 420),
    },
    { key: "volume", ...sound, onClick: panel("volume", 280, 200), onWheel: turnVolume },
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
            <BarButton
              key={item.key}
              label={item.label}
              onClick={item.onClick}
              onWheel={item.onWheel}
              style={item.color ? { color: item.color } : undefined}
            >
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
