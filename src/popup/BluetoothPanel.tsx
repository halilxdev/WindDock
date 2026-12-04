import { invoke } from "@tauri-apps/api/core";
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { BluetoothIcon, SettingsIcon } from "../bar/icons";
import type { BluetoothState } from "../types";
import styles from "./Popup.module.css";
import { Switch } from "../ui/Switch";
import { usePolled } from "./usePolled";

/** Bluetooth: radio switch and paired devices, with the battery of those that are connected. */
export function BluetoothPanel() {
  const { t } = useTranslation();
  const load = useCallback(() => invoke<BluetoothState>("bluetooth_state"), []);
  const [state, refresh] = usePolled(load, 2000);

  const toggle = async (on: boolean) => {
    await invoke("set_bluetooth", { on });
    await refresh();
  };

  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <BluetoothIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("bluetooth.title")}</span>
        {state?.on != null && (
          <Switch checked={state.on} label={t("bluetooth.toggle")} onChange={toggle} />
        )}
      </div>
      <div className={styles.list}>
        {state?.on == null && state && <p className={styles.note}>{t("bluetooth.unavailable")}</p>}
        {state?.on === false && <p className={styles.note}>{t("bluetooth.off")}</p>}
        {state?.on && state.devices.length === 0 && (
          <p className={styles.note}>{t("bluetooth.noDevices")}</p>
        )}
        {state?.on &&
          state.devices.map((device) => (
            <div
              key={device.name}
              className={styles.deviceRow}
              data-connected={device.connected || undefined}
            >
              <span className={styles.titleText}>{device.name}</span>
              <span className={styles.meta}>
                {device.connected && device.battery != null
                  ? `${device.battery} %`
                  : device.connected
                    ? t("bluetooth.connected")
                    : t("bluetooth.paired")}
              </span>
            </div>
          ))}
      </div>
      <button
        type="button"
        className={styles.row}
        onClick={() => {
          void invoke("open_target", { target: "ms-settings:bluetooth" });
          void invoke("hide_popup");
        }}
      >
        <SettingsIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("bluetooth.settings")}</span>
      </button>
    </div>
  );
}
