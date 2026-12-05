import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { Switch } from "../ui/Switch";
import type { LifecycleState } from "../types";
import styles from "./Settings.module.css";

/** General page: "start with Windows" and "Uninstall WindDock…" (see src-tauri/src/lifecycle.rs). */
export function LifecycleSection() {
  const { t } = useTranslation();
  const [state, setState] = useState<LifecycleState | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<LifecycleState>("lifecycle_state")
      .then(setState)
      .catch((err) => setError(String(err)));
  }, []);

  const setStartWithWindows = (enabled: boolean) => {
    setState((old) => old && { ...old, start_with_windows: enabled });
    invoke("set_start_with_windows", { enabled }).catch((err) => {
      setState((old) => old && { ...old, start_with_windows: !enabled });
      setError(String(err));
    });
  };

  const uninstall = () => {
    invoke("start_uninstall").catch((err) => {
      setConfirming(false);
      setError(String(err));
    });
  };

  return (
    <>
      {error && <p className={styles.error}>{t("settings.lifecycle.error", { error })}</p>}
      {state && (
        <>
          <Field as="div" label={t("settings.lifecycle.startWithWindows")}>
            <Switch
              checked={state.start_with_windows}
              label={t("settings.lifecycle.startWithWindows")}
              onChange={setStartWithWindows}
            />
          </Field>
          {!state.autostart_active && <p className={styles.note}>{t("settings.lifecycle.devNote")}</p>}
          <div className={styles.actions}>
            {confirming ? (
              <>
                <Button variant="primary" onClick={uninstall}>
                  {t("settings.lifecycle.uninstallYes")}
                </Button>
                <Button onClick={() => setConfirming(false)}>{t("settings.lifecycle.cancel")}</Button>
              </>
            ) : (
              <Button disabled={!state.can_uninstall} onClick={() => setConfirming(true)}>
                {t("settings.lifecycle.uninstall")}
              </Button>
            )}
          </div>
          {confirming && <p className={styles.note}>{t("settings.lifecycle.uninstallConfirm")}</p>}
          {!state.can_uninstall && <p className={styles.note}>{t("settings.lifecycle.uninstallUnavailable")}</p>}
        </>
      )}
    </>
  );
}
