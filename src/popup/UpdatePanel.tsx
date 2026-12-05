import { useTranslation } from "react-i18next";
import { UpdateDetails, UpdateIcon } from "../update/UpdateDetails";
import { useUpdateStatus } from "../update/useUpdate";
import styles from "./Popup.module.css";

/** The update proposed by the dock button: what is new, and the button to install it. */
export function UpdatePanel() {
  const { t } = useTranslation();
  const [status] = useUpdateStatus();
  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <span className={styles.rowGlyph}>
          <UpdateIcon />
        </span>
        <span className={styles.titleText}>{t("update.title")}</span>
      </div>
      <div className={styles.issue}>
        {status?.available ? (
          <UpdateDetails info={status.available} installing={status.installing} />
        ) : (
          <p className={styles.note}>{t("update.none")}</p>
        )}
      </div>
    </div>
  );
}
