import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { openPopup } from "../bar/apps";
import type { Place } from "../types";
import { fetchWeather, tileSky, type Weather } from "./weather";
import { SkyIcon } from "./weatherIcons";
import panel from "./WidgetPanel.module.css";
import styles from "./WeatherSection.module.css";

/** How often the weather is read again, in milliseconds (Open-Meteo updates every 15 min). */
const REFRESH_MS = 15 * 60 * 1000;
/** After a failure (offline at startup), the next try, in milliseconds. */
const RETRY_MS = 60 * 1000;

/** The weather: sky, temperature, today's low and high (the city is in the tooltip). A click
 *  shows the forecast, or without a city opens the settings. */
export function WeatherSection({ place, isClick }: { place: Place | null; isClick: (event: MouseEvent) => boolean }) {
  const { t } = useTranslation();
  const [weather, setWeather] = useState<Weather | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setWeather(null);
    setFailed(false);
    if (!place) return;
    let alive = true;
    let timer: number | undefined;
    const load = async () => {
      try {
        const next = await fetchWeather(place);
        if (!alive) return;
        setWeather(next);
        setFailed(false);
        timer = window.setTimeout(load, REFRESH_MS);
      } catch {
        if (!alive) return;
        setFailed(true);
        timer = window.setTimeout(load, RETRY_MS);
      }
    };
    void load();
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [place?.latitude, place?.longitude]);

  const open = (event: MouseEvent<HTMLButtonElement>) => {
    if (!isClick(event)) return;
    if (!place) {
      void invoke("open_settings", { page: "widgets" });
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({
      key: `forecast:${getCurrentWebviewWindow().label}`,
      kind: "forecast",
      anchor_x: rect.left + rect.width / 2,
      width: 320,
      height: 440,
      payload: { place },
    });
  };

  const sky = !place ? "partly" : weather ? tileSky(weather) : "cloudy";

  return (
    <button type="button" className={panel.section} title={place?.name} onClick={open}>
      <span className={`${panel.picture} ${styles.tile}`} data-sky={sky}>
        <SkyIcon
          className={styles.icon}
          sky={weather?.sky ?? (place ? "cloudy" : "partly")}
          isDay={weather?.isDay ?? true}
        />
      </span>
      {!place ? (
        <span className={panel.muted}>{t("widget.weather.pickCity")}</span>
      ) : weather ? (
        <span className={panel.details}>
          <span className={`${panel.muted} ${styles.sky}`}>{t(`widget.weather.sky.${weather.sky}`)}</span>
          <span className={styles.temperature}>
            {t("widget.weather.degrees", { value: weather.temperature })}
            <span className={`${panel.muted} ${styles.range}`}>
              {t("widget.weather.range", { min: weather.min, max: weather.max })}
            </span>
          </span>
        </span>
      ) : (
        failed && <span className={panel.muted}>{t("widget.weather.unavailable")}</span>
      )}
    </button>
  );
}
