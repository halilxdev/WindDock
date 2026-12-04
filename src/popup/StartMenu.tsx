import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { LockIcon, PowerIcon, RestartIcon, SettingsIcon, SignOutIcon, SleepIcon } from "../bar/icons";
import styles from "./Popup.module.css";

type PowerAction = "lock" | "sleep" | "signout" | "restart" | "shutdown";

const POWER: { action: PowerAction; Icon: typeof LockIcon; confirm: boolean }[] = [
  { action: "lock", Icon: LockIcon, confirm: false },
  { action: "sleep", Icon: SleepIcon, confirm: false },
  { action: "signout", Icon: SignOutIcon, confirm: true },
  { action: "restart", Icon: RestartIcon, confirm: true },
  { action: "shutdown", Icon: PowerIcon, confirm: true },
];

/** The Start popup: the basics only (power, Windows settings, WinDock). Typing opens the search. */
export function StartMenu() {
  const { t } = useTranslation();
  // The destructive action waiting for a second click.
  const [pending, setPending] = useState<PowerAction | null>(null);

  // Any printable character switches to the search popup, in the same place, with that character.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key.length !== 1 || event.ctrlKey || event.altKey || event.metaKey) return;
      event.preventDefault();
      void invoke("popup_switch", { kind: "search", query: event.key });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const close = () => invoke("hide_popup");

  const power = (action: PowerAction, needsConfirm: boolean) => {
    if (needsConfirm && pending !== action) {
      setPending(action);
      return;
    }
    void invoke("power_action", { action });
    void close();
  };

  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <span className={styles.titleText}>{t("start.title")}</span>
        <span className={styles.meta}>{t("start.hint")}</span>
      </div>

      <button
        type="button"
        className={styles.row}
        onClick={() => {
          void invoke("open_config_folder");
          void close();
        }}
      >
        <SettingsIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("start.options")}</span>
      </button>
      <button
        type="button"
        className={styles.row}
        onClick={() => {
          void invoke("open_target", { target: "ms-settings:" });
          void close();
        }}
      >
        <SettingsIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("start.windowsSettings")}</span>
      </button>
      <button type="button" className={styles.row} onClick={() => invoke("quit_app")}>
        <PowerIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("start.quit")}</span>
      </button>

      <div className={styles.sectionHeader}>
        <span className={styles.titleText}>{t("start.power")}</span>
        {pending && (
          <span className={styles.meta}>
            {t("start.confirm")} : {t(`start.${pending}`)}
          </span>
        )}
      </div>
      <div className={styles.powerRow}>
        {POWER.map(({ action, Icon, confirm }) => (
          <button
            key={action}
            type="button"
            className={styles.iconButton}
            data-armed={pending === action || undefined}
            aria-label={t(`start.${action}`)}
            title={t(`start.${action}`)}
            onClick={() => power(action, confirm)}
          >
            <Icon />
          </button>
        ))}
      </div>
    </div>
  );
}
