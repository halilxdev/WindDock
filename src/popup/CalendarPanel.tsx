import { invoke } from "@tauri-apps/api/core";
import { useState, type CSSProperties, type WheelEvent } from "react";
import { useTranslation } from "react-i18next";
import { BellIcon, ChevronLeftIcon, ChevronRightIcon, SettingsIcon } from "../bar/icons";
import { useNow } from "../bar/useNow";
import { useWheelSteps } from "../ui/useWheelSteps";
import popup from "./Popup.module.css";
import styles from "./CalendarPanel.module.css";

/** Six weeks always, so that the popup keeps its height (its buttons must not move). */
const CELLS = 42;
/** Wheel travel that turns a page, and the shortest time between two pages (ms). */
const WHEEL_UNIT = 24;
const WHEEL_PAUSE = 150;

type WeekInfo = { firstDay: number };

/** First day of the week in the user's region: 1 Monday … 7 Sunday. */
function firstDayOfWeek(): number {
  const locale = new Intl.Locale(navigator.language) as Intl.Locale & {
    getWeekInfo?: () => WeekInfo;
    weekInfo?: WeekInfo;
  };
  return locale.getWeekInfo?.().firstDay ?? locale.weekInfo?.firstDay ?? 1;
}

/** The days shown for a month: its weeks, completed by the days of its neighbours. */
function monthDays(year: number, month: number, weekStart: number): Date[] {
  const isoDay = new Date(year, month, 1).getDay() || 7;
  const lead = (isoDay - weekStart + 7) % 7;
  return Array.from({ length: CELLS }, (_, index) => new Date(year, month, 1 - lead + index));
}

/** The calendar under the clock: today, one month at a time (arrows or mouse wheel), and the way
 *  to the notifications, as the clock of the Windows taskbar opens them. */
export function CalendarPanel() {
  const { t, i18n } = useTranslation();
  const now = useNow();
  // Months away from the current one, and which way the last change went (for the slide).
  const [offset, setOffset] = useState(0);
  const [direction, setDirection] = useState(1);
  const wheel = useWheelSteps(WHEEL_UNIT, WHEEL_PAUSE);
  const shown = new Date(now.getFullYear(), now.getMonth() + offset, 1);
  const days = monthDays(shown.getFullYear(), shown.getMonth(), firstDayOfWeek());
  const format = (options: Intl.DateTimeFormatOptions, date: Date) =>
    new Intl.DateTimeFormat(i18n.language, options).format(date);

  const move = (step: number) => {
    setDirection(step);
    setOffset((months) => months + step);
  };
  const today = () => {
    setDirection(offset > 0 ? -1 : 1);
    setOffset(0);
  };
  const onWheel = (event: WheelEvent) => {
    const step = wheel(event);
    if (step) move(step);
  };

  return (
    <div className={popup.panel} onWheel={onWheel}>
      <div className={styles.now}>
        <span className={styles.time}>{format({ hour: "2-digit", minute: "2-digit" }, now)}</span>
        <span className={styles.date}>{format({ weekday: "long", day: "numeric", month: "long" }, now)}</span>
      </div>

      <div className={styles.header}>
        <button type="button" className={styles.month} onClick={today} title={t("calendar.today")}>
          {format({ month: "long", year: "numeric" }, shown)}
        </button>
        <button type="button" className={popup.iconButton} aria-label={t("calendar.previous")} onClick={() => move(-1)}>
          <ChevronLeftIcon />
        </button>
        <button type="button" className={popup.iconButton} aria-label={t("calendar.next")} onClick={() => move(1)}>
          <ChevronRightIcon />
        </button>
      </div>

      <div className={styles.grid} aria-hidden="true">
        {days.slice(0, 7).map((day) => (
          <span key={day.getDay()} className={styles.weekday}>
            {format({ weekday: "narrow" }, day)}
          </span>
        ))}
      </div>
      <div
        key={offset}
        className={styles.grid}
        role="list"
        aria-label={format({ month: "long", year: "numeric" }, shown)}
        style={{ "--slide": direction } as CSSProperties}
        data-month
      >
        {days.map((day) => (
          <span
            key={day.getTime()}
            role="listitem"
            className={styles.day}
            data-outside={day.getMonth() !== shown.getMonth() || undefined}
            aria-current={day.toDateString() === now.toDateString() ? "date" : undefined}
            aria-label={format({ day: "numeric", month: "long" }, day)}
          >
            {day.getDate()}
          </span>
        ))}
      </div>

      <div className={popup.footerRow}>
        <button
          type="button"
          className={popup.row}
          onClick={async () => {
            // The popup closes first: the notification center must keep the focus it takes.
            await invoke("hide_popup");
            void invoke("open_notification_center");
          }}
        >
          <BellIcon className={popup.rowGlyph} />
          <span className={popup.titleText}>{t("calendar.notifications")}</span>
        </button>
        <button
          type="button"
          className={popup.row}
          onClick={() => {
            void invoke("open_target", { target: "ms-settings:dateandtime" });
            void invoke("hide_popup");
          }}
        >
          <SettingsIcon className={popup.rowGlyph} />
          <span className={popup.titleText}>{t("calendar.settings")}</span>
        </button>
      </div>
    </div>
  );
}
