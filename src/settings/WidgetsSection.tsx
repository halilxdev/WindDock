import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Field, Select, TextInput } from "../ui/Field";
import { Switch } from "../ui/Switch";
import type { Place, WidgetsConfig } from "../types";
import { searchPlaces } from "../widgets/weather";
import styles from "./Settings.module.css";

/** Waiting time after the last key before searching, in milliseconds. */
const SEARCH_DELAY_MS = 350;
/** Lengths of a focus session offered in the list, in minutes. */
const SESSIONS = [10, 15, 20, 25, 30, 45, 50, 60, 90];

/** The Widgets page: the widgets of one monitor (for now the main one): the weather and its city,
 *  the system meters and the focus timer. */
export function WidgetsSection({ monitorId }: { monitorId: string }) {
  const { t, i18n } = useTranslation();
  const [widgets, setWidgets] = useState<WidgetsConfig | null>(null);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Place[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    invoke<WidgetsConfig>("get_widgets", { monitorId })
      .then(setWidgets)
      .catch(() => setWidgets(null));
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
    setWidgets((old) => old && { ...old, weather: { ...old.weather, enabled, place: place ?? old.weather.place } });
    void invoke("save_weather_widget", { monitorId, enabled, place: place ?? null });
  };

  /** The widgets without settings of their own, and the timer: saved together. */
  const saveOthers = (change: Partial<Pick<WidgetsConfig, "system" | "batteries" | "timer">>) => {
    if (!widgets) return;
    const next = { ...widgets, ...change };
    setWidgets(next);
    void invoke("save_widgets", {
      monitorId,
      system: next.system,
      batteries: next.batteries,
      timer: next.timer,
    });
  };

  if (!widgets) return null;
  const { weather, system, batteries, timer } = widgets;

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
        </>
      )}
      <Field as="div" label={t("settings.widgets.system")}>
        <Switch checked={system} label={t("settings.widgets.system")} onChange={(on) => saveOthers({ system: on })} />
      </Field>
      <Field as="div" label={t("settings.widgets.batteries")}>
        <Switch
          checked={batteries}
          label={t("settings.widgets.batteries")}
          onChange={(on) => saveOthers({ batteries: on })}
        />
      </Field>
      <Field as="div" label={t("settings.widgets.timer")}>
        <Switch
          checked={timer.enabled}
          label={t("settings.widgets.timer")}
          onChange={(enabled) => saveOthers({ timer: { ...timer, enabled } })}
        />
      </Field>
      {timer.enabled && (
        <>
          <Field label={t("settings.widgets.duration")}>
            <Select
              value={timer.minutes}
              onChange={(event) => saveOthers({ timer: { ...timer, minutes: Number(event.target.value) } })}
            >
              {/* A length set by hand in config.json stays in the list. */}
              {[...new Set([...SESSIONS, timer.minutes])]
                .sort((a, b) => a - b)
                .map((minutes) => (
                  <option key={minutes} value={minutes}>
                    {t("settings.widgets.minutes", { count: minutes })}
                  </option>
                ))}
            </Select>
          </Field>
          <Field as="div" label={t("settings.widgets.sound")}>
            <Switch
              checked={timer.sound}
              label={t("settings.widgets.sound")}
              onChange={(sound) => saveOthers({ timer: { ...timer, sound } })}
            />
          </Field>
        </>
      )}
      <p className={styles.note}>{t("settings.widgets.hint")}</p>
    </>
  );
}
