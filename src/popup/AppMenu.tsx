import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { appKey, canLaunch, openNewWindow, type AppMenuPayload } from "../bar/apps";
import { CloseIcon, NewWindowIcon, PinIcon, UnpinIcon } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import styles from "./Popup.module.css";

/** Context menu of an app button: a new window, pin or unpin, close its windows. */
export function AppMenu({ payload }: { payload: AppMenuPayload }) {
  const { t } = useTranslation();
  const { entry, monitorId, pinned, appOrder } = payload;
  const icon = useIcon(entry.iconKey);
  const close = () => invoke("hide_popup");

  /** Runs the chosen action, then always closes the menu, even if the action failed. */
  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
    } finally {
      await close();
    }
  };

  const togglePin = () =>
    run(() => {
      const next = entry.pinned
        ? pinned.filter((app) => appKey(app.aumid, app.exe) !== entry.key)
        : [...pinned, { aumid: entry.aumid, exe: entry.exe, name: entry.name }];
      return invoke("set_apps", { monitorId, pinned: next, appOrder });
    });

  const closeWindows = () =>
    run(() => Promise.all(entry.windows.map((window) => invoke("close_window", { id: window.id }))));

  return (
    <div className={styles.menu}>
      <div className={styles.title}>
        {icon && <img className={styles.titleIcon} src={icon} alt="" draggable={false} />}
        <span className={styles.titleText}>{entry.name}</span>
      </div>
      {canLaunch(entry) && (
        <button type="button" className={styles.row} onClick={() => run(async () => openNewWindow(entry))}>
          <NewWindowIcon className={styles.rowGlyph} />
          <span className={styles.titleText}>{entry.windows.length > 0 ? t("menu.newWindow") : t("menu.open")}</span>
        </button>
      )}
      <button type="button" className={styles.row} onClick={togglePin}>
        {entry.pinned ? <UnpinIcon className={styles.rowGlyph} /> : <PinIcon className={styles.rowGlyph} />}
        <span className={styles.titleText}>{entry.pinned ? t("menu.unpin") : t("menu.pin")}</span>
      </button>
      {entry.windows.length > 0 && (
        <button type="button" className={styles.row} data-danger onClick={closeWindows}>
          <CloseIcon className={styles.rowGlyph} />
          <span className={styles.titleText}>{entry.windows.length > 1 ? t("menu.closeAll") : t("menu.close")}</span>
        </button>
      )}
    </div>
  );
}
