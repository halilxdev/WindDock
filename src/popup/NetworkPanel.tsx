import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { EthernetIcon, SettingsIcon, WifiIcon } from "../bar/icons";
import type { NetworkState, WifiNetwork } from "../types";
import styles from "./Popup.module.css";
import { Button } from "../ui/Button";
import { TextInput } from "../ui/Field";
import { Switch } from "../ui/Switch";
import { usePolled } from "./usePolled";

/** Network: the active connection (Wi-Fi or Ethernet) and the Wi-Fi networks around. */
export function NetworkPanel() {
  const { t } = useTranslation();
  const load = useCallback(() => invoke<NetworkState>("network_state"), []);
  const [state, refresh] = usePolled(load, 3000);
  const [scanned, setScanned] = useState<NetworkState | null>(null);
  const [scanning, setScanning] = useState(false);
  // The network being asked for a password, and the outcome of the last attempt.
  const [asking, setAsking] = useState<string | null>(null);
  const [password, setPassword] = useState("");
  const [message, setMessage] = useState<string | null>(null);

  const scan = useCallback(async () => {
    setScanning(true);
    try {
      setScanned(await invoke<NetworkState>("wifi_scan"));
    } catch {
      /* keep the last list */
    } finally {
      setScanning(false);
    }
  }, []);

  // One scan when the panel opens (the cached list shows meanwhile).
  useEffect(() => {
    void scan();
  }, [scan]);

  // A fresh scan result wins over the periodic read until the next read arrives.
  const view = state && scanned ? { ...state, networks: scanned.networks.length ? scanned.networks : state.networks } : state;
  const wifiOn = view?.wifi_on ?? null;

  const connect = async (network: WifiNetwork, withPassword?: string) => {
    setMessage(null);
    const result = await invoke<string>("wifi_connect", { ssid: network.ssid, password: withPassword ?? null });
    if (result === "connected") {
      setAsking(null);
      setPassword("");
    } else if (result === "needs-password" && network.secured) {
      setAsking(network.ssid);
      if (withPassword) setMessage(t("network.wrongPassword"));
    } else {
      setMessage(t("network.failed"));
    }
    await refresh();
  };

  const toggleWifi = async (on: boolean) => {
    await invoke("set_wifi", { on });
    await refresh();
    if (on) setTimeout(scan, 1500);
  };

  const active = view?.connection;
  const wired = active?.kind === "ethernet" ? active : null;
  // A PC without Wi-Fi: the panel is about the cable.
  const wiredOnly = view != null && wifiOn == null;

  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <span className={styles.tile} data-quiet={!active || undefined}>
          {wiredOnly ? <EthernetIcon /> : <WifiIcon />}
        </span>
        <span className={styles.titleText}>{wiredOnly ? t("network.ethernet") : t("network.wifi")}</span>
        {wifiOn != null && <Switch checked={wifiOn} label={t("network.toggle")} onChange={toggleWifi} />}
      </div>

      <div className={styles.list}>
        {wired && (
          <div className={styles.deviceRow} data-connected>
            <span className={styles.tile}>
              <EthernetIcon />
            </span>
            <span className={styles.rowText}>
              <span className={styles.titleText}>{wired.name}</span>
              <span className={styles.sub} data-accent>
                {t("network.connected")}
              </span>
            </span>
          </div>
        )}
        {wiredOnly && !wired && <p className={styles.note}>{t("network.noWifi")}</p>}
        {wifiOn === false && <p className={styles.note}>{t("network.wifiOff")}</p>}
        {wifiOn && scanning && !view?.networks.length && <p className={styles.note}>{t("network.scanning")}</p>}
        {wifiOn && !scanning && view?.networks.length === 0 && <p className={styles.note}>{t("network.noNetworks")}</p>}
        {wifiOn &&
          view?.networks.map((network) => (
            <div key={network.ssid}>
              <button
                type="button"
                className={styles.deviceRow}
                data-connected={network.connected || undefined}
                data-available
                onClick={() => (network.connected ? invoke("wifi_disconnect").then(refresh) : connect(network))}
                title={network.connected ? t("network.disconnect") : t("network.connect")}
              >
                <span className={styles.tile} data-quiet={!network.connected || undefined}>
                  <WifiIcon />
                </span>
                <span className={styles.rowText}>
                  <span className={styles.titleText}>{network.ssid}</span>
                  <span className={styles.sub} data-accent={network.connected || undefined}>
                    {network.connected ? t("network.connected") : network.secured ? t("network.secured") : t("network.open")}
                  </span>
                </span>
                <span className={styles.signal} data-level={Math.max(1, network.signal)} aria-hidden="true">
                  <i />
                  <i />
                  <i />
                  <i />
                </span>
              </button>
              {asking === network.ssid && (
                <form
                  className={styles.passwordRow}
                  onSubmit={(event) => {
                    event.preventDefault();
                    void connect(network, password);
                  }}
                >
                  <TextInput
                    type="password"
                    autoFocus
                    value={password}
                    placeholder={t("network.password")}
                    aria-label={t("network.password")}
                    onChange={(event) => setPassword(event.target.value)}
                  />
                  <Button type="submit" variant="primary">
                    {t("network.connect")}
                  </Button>
                </form>
              )}
            </div>
          ))}
        {message && <p className={styles.note}>{message}</p>}
      </div>

      <div className={styles.footerRow}>
        <button
          type="button"
          className={styles.row}
          onClick={() => {
            void invoke("open_target", { target: "ms-settings:network" });
            void invoke("hide_popup");
          }}
        >
          <SettingsIcon className={styles.rowGlyph} />
          <span className={styles.titleText}>{t("network.settings")}</span>
        </button>
      </div>
    </div>
  );
}
