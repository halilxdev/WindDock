import type { MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { PauseIcon, PlayIcon, RestartIcon } from "../bar/icons";
import type { TimerSettings } from "../types";
import { useWheelSteps } from "../ui/useWheelSteps";
import { clock, useFocusTimer } from "./useFocusTimer";
import panel from "./WidgetPanel.module.css";
import styles from "./FocusTimer.module.css";

/** Radius of the ring, in the 40 units of the drawing. */
const RADIUS = 17;
/** Wheel travel for one minute, in pixels (a mouse notch is 100). */
const WHEEL_STEP = 100;

/** The focus timer: a ring that empties, the time left, and a reset once started. */
export function FocusTimer({
  monitorId,
  settings,
  isClick,
}: {
  monitorId: string;
  settings: TimerSettings;
  isClick: (event: MouseEvent) => boolean;
}) {
  const { t } = useTranslation();
  const timer = useFocusTimer(`winddock.timer.${monitorId}`, settings.minutes, settings.sound);
  const steps = useWheelSteps(WHEEL_STEP);
  const length = 2 * Math.PI * RADIUS;
  const share = timer.session === "done" ? 1 : Math.min(timer.left / timer.length, 1);
  const status = {
    idle: t("widget.timer.focus"),
    running: t("widget.timer.focus"),
    paused: t("widget.timer.paused"),
    done: t("widget.timer.done"),
  }[timer.session];
  const action = {
    idle: t("widget.timer.start"),
    running: t("widget.timer.pause"),
    paused: t("widget.timer.resume"),
    done: t("widget.timer.reset"),
  }[timer.session];

  return (
    <div className={styles.timer} data-state={timer.session}>
      <button
        type="button"
        className={panel.section}
        aria-label={action}
        title={timer.session === "idle" ? t("widget.timer.hint") : action}
        onClick={(event) => {
          if (isClick(event)) timer.toggle();
        }}
        onWheel={(event) => {
          // Wheel up: longer.
          const turned = steps(event);
          if (turned) timer.adjust(-turned);
        }}
      >
        <span className={`${panel.picture} ${styles.picture}`}>
          <svg className={styles.ring} viewBox="0 0 40 40" aria-hidden>
            <circle className={styles.track} cx="20" cy="20" r={RADIUS} />
            <circle
              className={styles.value}
              cx="20"
              cy="20"
              r={RADIUS}
              strokeDasharray={`${length * share} ${length}`}
            />
          </svg>
          {timer.session === "running" ? (
            <PauseIcon className={styles.icon} />
          ) : (
            <PlayIcon className={styles.icon} />
          )}
        </span>
        <span className={panel.details}>
          <span className={styles.time}>{clock(timer.left)}</span>
          <span className={`${panel.muted} ${styles.status}`}>{status}</span>
        </span>
      </button>
      {timer.session !== "idle" && (
        <button
          type="button"
          className={styles.reset}
          aria-label={t("widget.timer.reset")}
          title={t("widget.timer.reset")}
          // Its own press: not the start of a drag of the panel.
          onPointerDown={(event) => event.stopPropagation()}
          onClick={timer.reset}
        >
          <RestartIcon />
        </button>
      )}
    </div>
  );
}
