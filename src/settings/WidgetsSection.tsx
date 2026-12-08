import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field, TextInput } from "../ui/Field";
import { Switch } from "../ui/Switch";
import type { Place, WeatherWidgetConfig } from "../types";
import { searchPlaces } from "../widgets/weather";
import styles from "./Settings.module.css";

/** Waiting time after the last key before searching, in milliseconds. */
const SEARCH_DELAY_MS = 350;

/** The Widgets page: the widgets of one monitor (for now the main one), the weather and its city. */
export function WidgetsSection({ monitorId }: { monitorId: string }) {
  const { t, i18n } = useTranslation();
  const [weather, setWeather] = useState<WeatherWidgetConfig | null>(null);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Place[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    invoke<WeatherWidgetConfig>("get_weather_widget", { monitorId })
      .then(setWeather)
      .catch(() => setWeather(null));
  }, [monitorId]);

  // Search as the user types, once they pause.
  useEffect(() => {
    const name = query.trim();
    if (name.length < 2) {
      setResults(null);
      return;
    }
    let alive = true;
    const timer = window.setTimeout(() => {
      searchPlaces(name, i18n.language.slice(0, 2))
        .then((places) => alive && (setResults(places), setFailed(false)))
        .catch(() => alive && setFailed(true));
    }, SEARCH_DELAY_MS);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [query, i18n.language]);

  const save = (enabled: boolean, place?: Place) => {
    setWeather((old) => ({ ...old, enabled, place: place ?? old?.place }));
    void invoke("save_weather_widget", { monitorId, enabled, place: place ?? null });
  };

  if (!weather) return null;

  return (
    <>
      <Field as="div" label={t("settings.widgets.weather")}>
        <Switch
          checked={weather.enabled}
          label={t("settings.widgets.weather")}
          onChange={(checked) => save(checked)}
        />
      </Field>
      {weather.enabled && (
        <>
          <Field label={t("settings.widgets.city")}>
            <TextInput
              // No city yet: typing starts one right away.
              autoFocus={!weather.place}
              value={query}
              placeholder={weather.place?.name ?? t("settings.widgets.cityPlaceholder")}
              onChange={(event) => setQuery(event.target.value)}
            />
          </Field>
          {failed && <p className={styles.note}>{t("settings.widgets.searchError")}</p>}
          {results && !failed && (
            <ul className={styles.list}>
              {results.map((place) => (
                <li key={`${place.latitude},${place.longitude}`} className={styles.item}>
                  <span className={styles.itemName}>{place.name}</span>
                  <Button
                    size="small"
                    onClick={() => {
                      save(true, place);
                      setQuery("");
                    }}
                  >
                    {t("settings.widgets.choose")}
                  </Button>
                </li>
              ))}
              {results.length === 0 && <li className={styles.empty}>{t("settings.widgets.noResult")}</li>}
            </ul>
          )}
          <p className={styles.note}>{t("settings.widgets.privacy")}</p>
          <p className={styles.note}>{t("settings.widgets.hint")}</p>
        </>
      )}
    </>
  );
}
