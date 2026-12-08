import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { BarButton } from "./BarButton";
import { MusicIcon, NextIcon, PauseIcon, PlayIcon, PreviousIcon } from "./icons";
import type { MediaState } from "../types";
import styles from "./MediaSection.module.css";

/** How often what plays is read (ms). */
const POLL_MS = 1500;

/**
 * What plays now: the state, and the cover of the current track. The backend sends the cover
 * only when the track changes, so it is kept here until the next change.
 */
export function useMedia(enabled: boolean): [MediaState | null, string | null, () => void] {
  const [state, setState] = useState<MediaState | null>(null);
  const [cover, setCover] = useState<string | null>(null);
  const track = useRef<string | null>(null);

  const refresh = useCallback(() => {
    invoke<MediaState>("media_state", { known: track.current })
      .then((next) => {
        if (next.track !== track.current) {
          track.current = next.available ? next.track : null;
          setCover(next.cover);
        }
        setState(next);
      })
      .catch(() => setState(null));
  }, []);

  useEffect(() => {
    if (!enabled) return;
    refresh();
    const timer = globalThis.setInterval(refresh, POLL_MS);
    return () => globalThis.clearInterval(timer);
  }, [enabled, refresh]);

  return [state, cover, refresh];
}

/**
 * The media player of the dock: cover, title and artist of what plays (Spotify, a browser, VLC...)
 * and previous / play-pause / next. On a compact (portrait) dock only the cover and the buttons.
 * The dock only shows it while something plays (`useMedia`, called by the dock).
 */
export function MediaSection({
  compact,
  glow,
  state,
  cover,
  refresh,
}: {
  compact: boolean;
  /** The colours of the cover light the glass (a setting of the monitor). */
  glow: boolean;
  state: MediaState | null;
  cover: string | null;
  refresh: () => void;
}) {
  const { t } = useTranslation();
  // When nothing plays any more, the dock closes this section: it keeps showing the last track
  // while it does, instead of emptying first.
  const last = useRef<{ state: MediaState; cover: string | null } | null>(null);
  if (state?.available) last.current = { state, cover };
  const shown = state?.available ? { state, cover } : last.current;

  const control = (action: "previous" | "toggle" | "next") => () => {
    void invoke("media_control", { action }).finally(refresh);
  };

  const label = shown ? `${shown.state.title} · ${shown.state.artist}` : t("bar.media.none");

  return (
    <div
      className={styles.media}
      data-compact={compact || undefined}
      data-playing={shown?.state.playing || undefined}
      title={label}
    >
      {glow && shown?.cover && (
        // The colours of the cover spill onto the glass while it plays.
        <div className={styles.ambient} aria-hidden>
          <img key={shown.state.track} src={shown.cover} alt="" draggable={false} />
        </div>
      )}
      <div className={styles.cover}>
        {shown?.cover ? (
          <img key={shown.state.track} src={shown.cover} alt="" draggable={false} />
        ) : (
          <MusicIcon className={styles.coverIcon} />
        )}
      </div>
      {!compact && (
        <div key={shown?.state.track} className={styles.text}>
          <span className={styles.title}>{shown ? shown.state.title : t("bar.media.none")}</span>
          {shown?.state.artist && <span className={styles.artist}>{shown.state.artist}</span>}
        </div>
      )}
      <div className={styles.controls}>
        <BarButton label={t("bar.media.previous")} disabled={!shown?.state.can_previous} onClick={control("previous")}>
          <PreviousIcon />
        </BarButton>
        <BarButton
          label={shown?.state.playing ? t("bar.media.pause") : t("bar.media.play")}
          disabled={!shown?.state.can_toggle}
          data-primary
          onClick={control("toggle")}
        >
          {shown?.state.playing ? <PauseIcon /> : <PlayIcon />}
        </BarButton>
        <BarButton label={t("bar.media.next")} disabled={!shown?.state.can_next} onClick={control("next")}>
          <NextIcon />
        </BarButton>
      </div>
    </div>
  );
}
