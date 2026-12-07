import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import type { UpdateStatus } from "../types";
import { UpdateDetails } from "../update/UpdateDetails";
import { useUpdateStatus } from "../update/useUpdate";
import styles from "./Settings.module.css";

/** Outcome of the last "Check for updates" click. */
type Checked = "idle" | "checking" | "done" | "failed";

/** General page: the current version, "Check for updates", and the update waiting, if any. */
export function UpdatesSection() {
  const { t } = useTranslation();
  const [status, setStatus] = useUpdateStatus();
  const [checked, setChecked] = useState<Checked>("idle");
  const [error, setError] = useState("");

  if (!status) return null;

  const check = () => {
    setChecked("checking");
    invoke<UpdateStatus>("check_for_update")
      .then((value) => {
        setStatus(value);
        setChecked("done");
      })
      .catch((reason) => {
        setError(String(reason));
        setChecked("failed");
      });
  };

  const hint = !status.configured
    ? t("settings.updates.notConfigured")
    : checked === "failed"
      ? t("settings.updates.failed", { error })
      : checked === "done" && !status.available
        ? t("settings.updates.upToDate")
        : undefined;

  return (
    <>
      <Field as="div" label={t("settings.updates.current", { version: status.current_version })} hint={hint}>
        <Button disabled={!status.configured || checked === "checking" || status.installing} onClick={check}>
          {checked === "checking" ? t("settings.updates.checking") : t("settings.updates.check")}
        </Button>
      </Field>
      {status.available && (
        <div className={styles.block}>
          <UpdateDetails info={status.available} installing={status.installing} />
        </div>
      )}
    </>
  );
}
