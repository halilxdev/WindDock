import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import styles from "./Bar.module.css";

/** Time until the next minute starts (ms), so that the clock changes right on the minute. */
function untilNextMinute(now: Date): number {
  return 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds());
}

/** The current time, refreshed on every minute. */
function useNow(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      const current = new Date();
      setNow(current);
      timer = setTimeout(tick, untilNextMinute(current));
    };
    timer = setTimeout(tick, untilNextMinute(new Date()));
    return () => clearTimeout(timer);
  }, []);
  return now;
}

/** Time, and the date under it unless the monitor is compact (portrait), in the interface language. */
export function Clock({ compact }: { compact: boolean }) {
  const { i18n } = useTranslation();
  const now = useNow();
  const time = new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit" }).format(now);
  const date = new Intl.DateTimeFormat(i18n.language, { weekday: "short", day: "numeric", month: "short" }).format(now);
  return (
    <div className={styles.clock}>
      <span className={styles.clockTime}>{time}</span>
      {!compact && <span className={styles.clockDate}>{date}</span>}
    </div>
  );
}
