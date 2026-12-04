import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { MuteIcon, SettingsIcon, VolumeIcon } from "../bar/icons";
import type { VolumeState } from "../types";
import styles from "./Popup.module.css";

/** How often the panel re-reads the volume, to follow changes made elsewhere. */
const REFRESH_MS = 600;

/** Master volume: slider, mute button and a shortcut to the Windows sound settings. */
export function VolumePanel() {
  const { t } = useTranslation();
  const [state, setState] = useState<VolumeState>({ level: 0, muted: false });
  // While the user drags, the slider shows what they set, not what was last read.
  const dragging = useRef(false);

  const refresh = useCallback(async () => {
    if (dragging.current) return;
    try {
      setState(await invoke<VolumeState>("get_volume"));
    } catch {
      /* no playback device: keep the last state */
    }
  }, []);

  useEffect(() => {
    void refresh();
    const timer = setInterval(refresh, REFRESH_MS);
    return () => clearInterval(timer);
  }, [refresh]);

  const setLevel = (level: number) => {
    setState({ level, muted: false });
    void invoke("set_volume", { level });
  };

  const toggleMute = () => {
    const muted = !state.muted;
    setState({ ...state, muted });
    void invoke("set_muted", { muted });
  };

  const shown = state.muted ? 0 : state.level;

  return (
    <div className={styles.panel}>
      <div className={styles.panelTitle}>
        <span className={styles.titleText}>{t("volume.title")}</span>
        <span className={styles.value}>{shown}</span>
      </div>
      <div className={styles.sliderRow}>
        <button
          type="button"
          className={styles.iconButton}
          aria-label={state.muted ? t("volume.unmute") : t("volume.mute")}
          title={state.muted ? t("volume.unmute") : t("volume.mute")}
          onClick={toggleMute}
        >
          {state.muted || state.level === 0 ? <MuteIcon /> : <VolumeIcon />}
        </button>
        <input
          className={styles.slider}
          type="range"
          min={0}
          max={100}
          value={shown}
          style={{ "--fill": `${shown}%` } as React.CSSProperties}
          aria-label={t("volume.title")}
          onPointerDown={() => (dragging.current = true)}
          onPointerUp={() => (dragging.current = false)}
          onPointerCancel={() => (dragging.current = false)}
          onChange={(event) => setLevel(Number(event.target.value))}
        />
      </div>
      <button
        type="button"
        className={styles.row}
        onClick={() => {
          void invoke("open_target", { target: "ms-settings:sound" });
          void invoke("hide_popup");
        }}
      >
        <SettingsIcon className={styles.rowGlyph} />
        <span className={styles.titleText}>{t("volume.settings")}</span>
      </button>
    </div>
  );
}
