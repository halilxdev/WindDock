import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field, TextInput } from "../ui/Field";
import { Switch } from "../ui/Switch";
import { buildIssueUrl } from "./bugReport";
import styles from "./BugReportSection.module.css";
import settingsStyles from "./Settings.module.css";

/** What the backend pre-fills the report with, already scrubbed of personal data. */
type BugReportInfo = { version: string; windows: string; log: string[] };

/** Longest title accepted (GitHub's own limit is much higher; this keeps the URL short). */
const TITLE_MAX = 200;

/** "Report a bug": the user reviews and edits every part of the report, then their browser
 * opens a pre-filled GitHub issue. Nothing leaves the machine before that click. */
export function BugReportSection() {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [steps, setSteps] = useState("");
  const [environment, setEnvironment] = useState("");
  const [log, setLog] = useState("");
  const [includeLog, setIncludeLog] = useState(false);
  const [trimmed, setTrimmed] = useState(false);
  const [failed, setFailed] = useState(false);

  const start = () => {
    setFailed(false);
    setTrimmed(false);
    invoke<BugReportInfo>("bug_report_info")
      .then((info) => {
        setEnvironment(`- WindDock: ${info.version}\n- ${info.windows}`);
        setLog(info.log.join("\n"));
        setOpen(true);
      })
      .catch(() => setFailed(true));
  };

  const send = () => {
    const lines = includeLog ? log.split("\n").filter((line) => line.trim() !== "") : [];
    const { url, trimmed: cut } = buildIssueUrl({ title, description, steps, environment, log: lines });
    setTrimmed(cut);
    invoke("open_target", { target: url }).catch(() => setFailed(true));
  };

  if (!open) {
    return (
      <>
        <h3 className={settingsStyles.subTitle}>{t("settings.bugReport.title")}</h3>
        <p className={settingsStyles.note}>{t("settings.bugReport.intro")}</p>
        {failed && <p className={settingsStyles.note}>{t("settings.bugReport.error")}</p>}
        <div className={settingsStyles.actions}>
          <Button onClick={start}>{t("settings.bugReport.open")}</Button>
        </div>
      </>
    );
  }

  return (
    <>
      <h3 className={settingsStyles.subTitle}>{t("settings.bugReport.title")}</h3>
      <p className={settingsStyles.note}>{t("settings.bugReport.review")}</p>
      <Field label={t("settings.bugReport.issueTitle")}>
        <TextInput
          value={title}
          maxLength={TITLE_MAX}
          placeholder={t("settings.bugReport.issueTitlePlaceholder")}
          onChange={(event) => setTitle(event.target.value)}
        />
      </Field>
      <label className={styles.block}>
        <span>{t("settings.bugReport.description")}</span>
        <textarea
          className={styles.area}
          value={description}
          placeholder={t("settings.bugReport.descriptionPlaceholder")}
          onChange={(event) => setDescription(event.target.value)}
        />
      </label>
      <label className={styles.block}>
        <span>{t("settings.bugReport.steps")}</span>
        <textarea
          className={styles.area}
          value={steps}
          placeholder={t("settings.bugReport.stepsPlaceholder")}
          onChange={(event) => setSteps(event.target.value)}
        />
      </label>
      <label className={styles.block}>
        <span>{t("settings.bugReport.environment")}</span>
        <textarea
          className={styles.area}
          value={environment}
          onChange={(event) => setEnvironment(event.target.value)}
        />
      </label>
      <Field as="div" label={t("settings.bugReport.includeLog")}>
        <Switch checked={includeLog} label={t("settings.bugReport.includeLog")} onChange={setIncludeLog} />
      </Field>
      {includeLog && (
        <label className={styles.block}>
          <span>{t("settings.bugReport.log")}</span>
          <textarea
            className={`${styles.area} ${styles.log}`}
            value={log}
            placeholder={t("settings.bugReport.logEmpty")}
            onChange={(event) => setLog(event.target.value)}
          />
        </label>
      )}
      <p className={settingsStyles.note}>{t("settings.bugReport.privacy")}</p>
      {trimmed && <p className={settingsStyles.note}>{t("settings.bugReport.trimmed")}</p>}
      {failed && <p className={settingsStyles.note}>{t("settings.bugReport.error")}</p>}
      <div className={settingsStyles.actions}>
        <Button variant="primary" disabled={title.trim() === ""} onClick={send}>
          {t("settings.bugReport.send")}
        </Button>
        <Button onClick={() => setOpen(false)}>{t("settings.bugReport.cancel")}</Button>
      </div>
    </>
  );
}
