import { useTranslation } from "react-i18next";
import { openPopup } from "./apps";
import { useNow } from "./useNow";
import styles from "./Bar.module.css";

/** Size of the calendar popup, in logical pixels (the height is the most it may take). */
const CALENDAR = { width: 280, height: 440 };

/** Time, and the date under it unless the monitor is compact (portrait), in the interface
 *  language. A click shows the calendar. */
export function Clock({ compact }: { compact: boolean }) {
  const { t, i18n } = useTranslation();
  const now = useNow();
  const time = new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit" }).format(now);
  const date = new Intl.DateTimeFormat(i18n.language, { weekday: "short", day: "numeric", month: "short" }).format(now);
  return (
    <button
      type="button"
      className={styles.clock}
      title={t("bar.clock")}
      onClick={(event) => {
        const rect = event.currentTarget.getBoundingClientRect();
        openPopup({ key: "calendar", kind: "calendar", anchor_x: rect.left + rect.width / 2, ...CALENDAR, payload: null });
      }}
    >
      <span className={styles.clockFace}>
        <span className={styles.clockTime}>{time}</span>
        {!compact && <span className={styles.clockDate}>{date}</span>}
      </span>
    </button>
  );
}
