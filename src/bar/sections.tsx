import { invoke } from "@tauri-apps/api/core";
import type { MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { BarButton } from "./BarButton";
import {
  BluetoothIcon,
  ChatIcon,
  SearchIcon,
  SettingsIcon,
  SparkIcon,
  VolumeIcon,
  WifiIcon,
  WindowsLogo,
} from "./icons";
import { openPopup } from "./apps";
import styles from "./Bar.module.css";

/** Start button + search. On a portrait monitor the search is only an icon. */
export function StartSection({ compact }: { compact: boolean }) {
  const { t } = useTranslation();
  return (
    <div className={styles.section}>
      <BarButton label={t("bar.start")} onClick={() => invoke("open_start_menu")}>
        <WindowsLogo />
      </BarButton>
      <BarButton label={t("bar.search")} wide={!compact} onClick={() => invoke("open_search")}>
        <SearchIcon />
        {!compact && <span>{t("bar.search")}</span>}
      </BarButton>
    </div>
  );
}

/** Widgets: start a conversation with Claude (more widgets will come). */
export function WidgetsSection() {
  const { t } = useTranslation();
  return (
    <div className={styles.section}>
      <BarButton
        label={t("bar.widgets.claudeChat")}
        onClick={() => invoke("open_target", { target: "https://claude.ai/new" })}
      >
        <SparkIcon />
      </BarButton>
      <BarButton
        label={t("bar.widgets.claudeChat")}
        onClick={() => invoke("open_target", { target: "https://claude.ai/new" })}
      >
        <ChatIcon />
      </BarButton>
    </div>
  );
}

/** Wi-Fi, Bluetooth, volume, settings. They open the matching Windows Settings page. */
export function SystemSection() {
  const { t } = useTranslation();
  const open = (target: string) => () => invoke("open_target", { target });
  /** Opens a popup above the clicked button. */
  const panel = (kind: "volume" | "bluetooth" | "network", width: number, height: number) => (event: MouseEvent<HTMLElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({ key: kind, kind, anchor_x: rect.left + rect.width / 2, width, height, payload: null });
  };
  return (
    <div className={styles.section}>
      <BarButton label={t("bar.system.wifi")} onClick={panel("network", 340, 420)}>
        <WifiIcon />
      </BarButton>
      <BarButton label={t("bar.system.bluetooth")} onClick={panel("bluetooth", 340, 380)}>
        <BluetoothIcon />
      </BarButton>
      <BarButton label={t("bar.system.volume")} onClick={panel("volume", 320, 168)}>
        <VolumeIcon />
      </BarButton>
      <BarButton label={t("bar.system.settings")} onClick={open("ms-settings:")}>
        <SettingsIcon />
      </BarButton>
    </div>
  );
}
