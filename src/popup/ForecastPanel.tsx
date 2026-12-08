import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import { SettingsIcon } from "../bar/icons";
import { percent } from "../i18n/format";
import type { Place } from "../types";
import { fetchForecast, tileSky, FORECAST_DAYS, type Forecast } from "../widgets/weather";
import { SkyIcon } from "../widgets/weatherIcons";
import popup from "./Popup.module.css";
import styles from "./ForecastPanel.module.css";

/** Below this chance (percent), rain is not worth mentioning. */
const RAIN_WORTH_NOTING = 30;

/** The weather widget, clicked: now, then the next days, their lows and highs on one scale. */
export function ForecastPanel({ place }: { place: Place }) {
  const { t, i18n } = useTranslation();
  const [forecast, setForecast] = useState<Forecast | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let alive = true;
    fetchForecast(place).then(
      (next) => alive && setForecast(next),
      () => alive && setFailed(true),
    );
    return () => {
      alive = false;
    };
  }, [place]);

  const degrees = (value: number) => t("widget.weather.degrees", { value });
  // Noon, local time: a bare date would be read as UTC and could name the day before.
  const weekday = (date: string) =>
    new Intl.DateTimeFormat(i18n.language, { weekday: "short" }).format(new Date(`${date}T12:00:00`));

  const days = forecast?.days ?? [];
  const low = Math.min(...days.map((day) => day.min));
  const high = Math.max(...days.map((day) => day.max));
  /** Position of a temperature on the scale of the week. */
  const at = (value: number) => `${((Math.min(high, Math.max(low, value)) - low) / Math.max(1, high - low)) * 100}%`;
  const now = forecast?.now;

  return (
    <div className={popup.panel}>
      <div className={styles.now}>
        <span className={styles.tile} data-sky={now ? tileSky(now) : "cloudy"}>
          <SkyIcon className={styles.tileGlyph} sky={now?.sky ?? "cloudy"} isDay={now?.isDay ?? true} />
        </span>
        <span className={styles.temperature}>{now ? degrees(now.temperature) : ""}</span>
        <span className={styles.where}>
          <span className={popup.titleText}>{place.name.split(",")[0]}</span>
          <span className={popup.sub}>{now && t(`widget.weather.sky.${now.sky}`)}</span>
        </span>
      </div>

      {failed ? (
        <p className={popup.note}>{t("widget.weather.unavailable")}</p>
      ) : (
        <ul className={styles.days}>
          {/* Keyed by place in the list: the empty rows shown while loading (which keep the
              height of the panel) are filled, not replaced. */}
          {Array.from({ length: forecast ? days.length : FORECAST_DAYS }, (_, index) => {
            const day = days[index];
            return (
              <li key={index} className={styles.day}>
                {day && (
                  <>
                    <span className={styles.name}>{index === 0 ? t("widget.weather.today") : weekday(day.date)}</span>
                    <span className={styles.sky} title={t(`widget.weather.sky.${day.sky}`)}>
                      <SkyIcon className={styles.glyph} sky={day.sky} isDay />
                      {day.rain >= RAIN_WORTH_NOTING && <span className={styles.rain}>{percent(day.rain)}</span>}
                    </span>
                    <span className={styles.min}>{degrees(day.min)}</span>
                    <span className={styles.range} style={{ "--from": at(day.min), "--to": at(day.max) } as CSSProperties}>
                      <span className={styles.fill} />
                      {index === 0 && now && <span className={styles.dot} style={{ left: at(now.temperature) }} />}
                    </span>
                    <span className={styles.max}>{degrees(day.max)}</span>
                  </>
                )}
              </li>
            );
          })}
        </ul>
      )}

      <div className={popup.footerRow}>
        <button
          type="button"
          className={popup.row}
          onClick={() => {
            void invoke("open_settings", { page: "widgets" });
            void invoke("hide_popup");
          }}
        >
          <SettingsIcon className={popup.rowGlyph} />
          <span className={popup.titleText}>{t("widget.weather.change")}</span>
        </button>
        <p className={styles.source}>{t("widget.weather.source")}</p>
      </div>
    </div>
  );
}
