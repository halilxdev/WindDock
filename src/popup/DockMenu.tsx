import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { ActivityIcon, SettingsIcon } from "../bar/icons";
import styles from "./Popup.module.css";
import { ThemeSwatches } from "./ThemeSwatches";

/** Right click on the dock or a widget: what one looks for on a taskbar. */
export function DockMenu() {
  const { t } = useTranslation();
  const run = (command: string) => () => {
    void invoke(command);
    void invoke("hide_popup");
  };

  return (
    <div className={styles.menu}>
      <button type="button" className={styles.row} onClick={run("open_task_manager")}>
        <ActivityIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("menu.taskManager")}</span>
      </button>
      <button type="button" className={styles.row} onClick={run("open_settings")}>
        <SettingsIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("menu.settings")}</span>
      </button>
      <ThemeSwatches />
    </div>
  );
}
