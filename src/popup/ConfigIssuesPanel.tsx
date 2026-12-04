import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { WarningIcon } from "../bar/icons";
import { useConfigIssues } from "../useConfigIssues";
import styles from "./Popup.module.css";

/** What is wrong with `config.json` or the theme, and what WindDock does meanwhile. */
export function ConfigIssuesPanel() {
  const { t } = useTranslation();
  const issues = useConfigIssues();
  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <span className={styles.rowGlyph}>
          <WarningIcon />
        </span>
        <span className={styles.titleText}>{t("configIssues.title")}</span>
      </div>
      <p className={styles.note}>{t("configIssues.hint")}</p>
      {issues.length === 0 && <p className={styles.note}>{t("configIssues.fixed")}</p>}
      {issues.map((issue) => (
        <div key={issue.source} className={styles.issue}>
          <span className={styles.issueSource}>{t(`configIssues.source.${issue.source}`)}</span>
          <span className={styles.issueMessage}>{issue.message}</span>
        </div>
      ))}
      <button
        type="button"
        className={styles.row}
        onClick={() => {
          void invoke("open_config_folder");
          void invoke("hide_popup");
        }}
      >
        <span className={styles.titleText}>{t("configIssues.open")}</span>
      </button>
    </div>
  );
}
