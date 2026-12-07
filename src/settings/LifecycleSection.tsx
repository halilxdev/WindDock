import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { Switch } from "../ui/Switch";
import type { LifecycleState } from "../types";
import styles from "./Settings.module.css";

/** "Start with Windows" and the uninstaller, as the backend sees them (src-tauri/src/lifecycle.rs). */
function useLifecycle() {
  const [state, setState] = useState<LifecycleState | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    invoke<LifecycleState>("lifecycle_state")
      .then(setState)
      .catch((err) => setError(String(err)));
  }, []);
  return { state, setState, error, setError };
}

/** General page: "Start WindDock with Windows". */
export function StartupSetting() {
  const { t } = useTranslation();
  const { state, setState, error, setError } = useLifecycle();

  const setStartWithWindows = (enabled: boolean) => {
    setState((old) => old && { ...old, start_with_windows: enabled });
    invoke("set_start_with_windows", { enabled }).catch((err) => {
      setState((old) => old && { ...old, start_with_windows: !enabled });
      setError(String(err));
    });
  };

  return (
    <>
      {state && (
        <Field
          as="div"
          label={t("settings.lifecycle.startWithWindows")}
          hint={state.autostart_active ? undefined : t("settings.lifecycle.devNote")}
        >
          <Switch
            checked={state.start_with_windows}
            label={t("settings.lifecycle.startWithWindows")}
            onChange={setStartWithWindows}
          />
        </Field>
      )}
      {error && <p className={styles.error}>{t("settings.lifecycle.error", { error })}</p>}
    </>
  );
}

/** General page: "Uninstall…", asked twice. */
export function UninstallSetting() {
  const { t } = useTranslation();
  const { state, error, setError } = useLifecycle();
  const [confirming, setConfirming] = useState(false);

  const uninstall = () => {
    invoke("start_uninstall").catch((err) => {
      setConfirming(false);
      setError(String(err));
    });
  };

  if (!state) return null;
  const hint = !state.can_uninstall
    ? t("settings.lifecycle.uninstallUnavailable")
    : confirming
      ? t("settings.lifecycle.uninstallConfirm")
      : undefined;

  return (
    <>
      <Field as="div" label={t("settings.lifecycle.remove")} hint={hint}>
        {confirming ? (
          <span className={styles.choices}>
            <Button variant="primary" onClick={uninstall}>
              {t("settings.lifecycle.uninstallYes")}
            </Button>
            <Button onClick={() => setConfirming(false)}>{t("settings.lifecycle.cancel")}</Button>
          </span>
        ) : (
          <Button disabled={!state.can_uninstall} onClick={() => setConfirming(true)}>
            {t("settings.lifecycle.uninstallShort")}
          </Button>
        )}
      </Field>
      {error && <p className={styles.error}>{t("settings.lifecycle.error", { error })}</p>}
    </>
  );
}
