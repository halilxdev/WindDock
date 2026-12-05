import type { SVGProps } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import type { UpdateInfo } from "../types";
import { useUpdateInstall } from "./useUpdate";
import styles from "./UpdateDetails.module.css";

/** Arrow into a tray: "a new version can be installed" (24 px grid, `currentColor`). */
export const UpdateIcon = (props: SVGProps<SVGSVGElement>) => (
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="1.8"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
    {...props}
  >
    <path d="M12 4v11" />
    <path d="M7.5 10.5L12 15l4.5-4.5" />
    <path d="M5 19h14" />
  </svg>
);

/**
 * A waiting update: its version, date and notes, and the "Install and restart" button with the
 * download progress. Shared by the dock popup and the settings.
 */
export function UpdateDetails({ info, installing }: { info: UpdateInfo; installing: boolean }) {
  const { t, i18n } = useTranslation();
  const { progress, error, install } = useUpdateInstall();
  const busy = installing || progress !== null;
  const percent =
    progress?.total ? Math.min(100, Math.round((progress.downloaded / progress.total) * 100)) : null;
  const date =
    info.date_ms != null
      ? new Intl.DateTimeFormat(i18n.language, { dateStyle: "long" }).format(new Date(info.date_ms))
      : null;

  return (
    <div className={styles.details}>
      <div className={styles.heading}>
        <span>{t("update.available", { version: info.version })}</span>
        {date && <span className={styles.muted}>{date}</span>}
      </div>
      {info.notes && <p className={styles.notes}>{info.notes}</p>}
      {busy && (
        <div className={styles.progress}>
          <div
            className={styles.track}
            role="progressbar"
            aria-label={t("update.downloading")}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent ?? undefined}
          >
            <div className={styles.fill} data-unknown={percent === null || undefined} style={{ width: `${percent ?? 100}%` }} />
          </div>
          <span className={styles.muted}>
            {percent === null ? t("update.downloading") : t("update.downloadingPercent", { percent })}
          </span>
        </div>
      )}
      {error && <p className={styles.error}>{t("update.failed", { error })}</p>}
      <div className={styles.actions}>
        <Button variant="primary" disabled={busy} onClick={install}>
          {t("update.install")}
        </Button>
      </div>
      <p className={styles.muted}>{t("update.hint")}</p>
    </div>
  );
}
