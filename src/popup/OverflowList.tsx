import { invoke } from "@tauri-apps/api/core";
import { clickApp, needsAttention, type AppEntry, type OverflowPayload } from "../bar/apps";
import { useIcon } from "../bar/useIcon";
import styles from "./Popup.module.css";

function Row({ entry }: { entry: AppEntry }) {
  const icon = useIcon(entry.iconKey);
  const open = async () => {
    clickApp(entry);
    await invoke("hide_popup");
  };
  return (
    <button type="button" className={styles.appRow} onClick={open}>
      {icon && <img className={styles.rowIcon} src={icon} alt="" draggable={false} />}
      <span className={styles.titleText}>{entry.windows[0]?.title ?? entry.name}</span>
      {needsAttention(entry) && <span className={styles.attentionDot} aria-hidden="true" />}
    </button>
  );
}

/** The apps that do not fit on the bar. */
export function OverflowList({ payload }: { payload: OverflowPayload }) {
  return (
    <div className={styles.list}>
      {payload.entries.map((entry) => (
        <Row key={entry.key} entry={entry} />
      ))}
    </div>
  );
}
