import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Card } from "../ui/Card";
import { Field, Select, TextInput } from "../ui/Field";
import { Segmented } from "../ui/Segmented";
import { Switch } from "../ui/Switch";
import type { Place, SettingsMonitor, SidebarSettings, SystemMeter, WidgetKind, WidgetSettings } from "../types";
import { searchPlaces } from "../widgets/weather";
import styles from "./Settings.module.css";
import own from "./WidgetsSection.module.css";

/** Waiting time after the last key before searching, in milliseconds. */
const SEARCH_DELAY_MS = 350;
/** Lengths of a focus session offered in the list, in minutes. */
const SESSIONS = [10, 15, 20, 25, 30, 45, 50, 60, 90];
/** Every widget, in the order they are offered. */
const KINDS: WidgetKind[] = ["weather", "system", "batteries", "timer"];
/** Every figure of the widget System, in the order they are offered, and how many it shows at most. */
const METERS: SystemMeter[] = ["processor", "memory", "gpu", "disk", "network"];
const MOST_METERS = 4;

/** The Widgets page: the widgets of each screen (which, in what order, in one dock or each in its
 *  own, or in a sidebar on a landscape screen) and their settings. */
export function WidgetsSection({ monitors }: { monitors: SettingsMonitor[] }) {
  const { t } = useTranslation();
  const [monitorId, setMonitorId] = useState(
    () => (monitors.find((monitor) => monitor.primary) ?? monitors[0])?.id ?? "",
  );
  const monitor = monitors.find((candidate) => candidate.id === monitorId);
  if (!monitor) return null;

  return (
    <div className={own.page}>
      {monitors.length > 1 && (
        <Segmented
          label={t("settings.widgets.screen")}
          value={monitorId}
          onChange={setMonitorId}
          options={monitors.map((candidate, index) => ({
            value: candidate.id,
            label: t("settings.monitor", { number: index + 1 }),
          }))}
        />
      )}
      {/* Remounted for each screen: its own settings, read afresh. */}
      <MonitorWidgets key={monitor.id} monitor={monitor} />
    </div>
  );
}

function MonitorWidgets({ monitor }: { monitor: SettingsMonitor }) {
  const { t, i18n } = useTranslation();
  const monitorId = monitor.id;
  const [widgets, setWidgets] = useState<WidgetSettings | null>(null);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Place[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [drives, setDrives] = useState<string[]>([]);

  useEffect(() => {
    void invoke<string[]>("system_drives").then(setDrives).catch(() => setDrives([]));
  }, []);

  const read = useCallback(
    () =>
      invoke<WidgetSettings>("get_widgets", { monitorId })
        .then(setWidgets)
        .catch(() => setWidgets(null)),
    [monitorId],
  );

  useEffect(() => {
    void read();
    // A widget may have been dragged to another screen meanwhile.
    const back = () => void read();
    window.addEventListener("focus", back);
    return () => window.removeEventListener("focus", back);
  }, [read]);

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

  if (!widgets) return null;
  const { shown, grouped, timer, place, meters, disk, sidebar } = widgets;
  // A portrait screen is too narrow for a sidebar: its widgets stay beside the dock.
  const landscape = monitor.orientation === "landscape";
  const inSidebar = landscape && sidebar.enabled;
  const hidden = KINDS.filter((kind) => !shown.includes(kind));
  const spareMeters = meters.length < MOST_METERS ? METERS.filter((meter) => !meters.includes(meter)) : [];

  const save = (change: Partial<WidgetSettings>) => {
    const next = { ...widgets, ...change };
    setWidgets(next);
    void invoke("save_widgets", {
      monitorId,
      shown: next.shown,
      grouped: next.grouped,
      timer: next.timer,
      meters: next.meters,
      disk: next.disk,
    });
  };

  const saveSidebar = (change: Partial<SidebarSettings>) => {
    const next = { ...sidebar, ...change };
    setWidgets({ ...widgets, sidebar: next });
    void invoke("save_sidebar", { monitorId, sidebar: next });
  };

  /** `list` with the item at `index` swapped with its neighbour `step` away. */
  const swap = <T,>(list: T[], index: number, step: number) => {
    const next = [...list];
    [next[index], next[index + step]] = [next[index + step], next[index]];
    return next;
  };

  const choose = (chosen: Place) => {
    setWidgets({ ...widgets, place: chosen });
    setQuery("");
    void invoke("save_weather_place", { monitorId, place: chosen });
  };

  return (
    <>
      <Card>
        {!monitor.enabled && !inSidebar && <p className={styles.note}>{t("settings.widgets.noDock")}</p>}
        {landscape && (
          <Field
            as="div"
            label={t("settings.widgets.sidebar")}
            hint={t(inSidebar ? "settings.widgets.sidebarOn" : "settings.widgets.sidebarOff")}
          >
            <Switch
              checked={inSidebar}
              label={t("settings.widgets.sidebar")}
              onChange={(on) => saveSidebar({ enabled: on })}
            />
          </Field>
        )}
        {inSidebar ? (
          <Field label={t("settings.widgets.side")} hint={t("settings.widgets.sideHint")}>
            <Select
              value={sidebar.side}
              onChange={(event) => saveSidebar({ side: event.target.value as SidebarSettings["side"] })}
            >
              {(["auto", "left", "right"] as const).map((side) => (
                <option key={side} value={side}>
                  {t(`settings.widgets.sides.${side}`)}
                </option>
              ))}
            </Select>
          </Field>
        ) : (
          <Field
            as="div"
            label={t("settings.widgets.grouped")}
            hint={t(grouped ? "settings.widgets.groupedOn" : "settings.widgets.groupedOff")}
          >
            <Switch checked={grouped} label={t("settings.widgets.grouped")} onChange={(on) => save({ grouped: on })} />
          </Field>
        )}

        <h3 className={styles.subTitle}>{t("settings.widgets.shown")}</h3>
        <ul className={styles.list}>
          {shown.map((kind, index) => (
            <li key={kind} className={styles.item}>
              <span className={styles.itemName}>{t(`settings.widgets.${kind}`)}</span>
              <Button
                size="small"
                disabled={index === 0}
                aria-label={t("settings.moveUp")}
                title={t("settings.moveUp")}
                onClick={() => save({ shown: swap(shown, index, -1) })}
              >
                ↑
              </Button>
              <Button
                size="small"
                disabled={index === shown.length - 1}
                aria-label={t("settings.moveDown")}
                title={t("settings.moveDown")}
                onClick={() => save({ shown: swap(shown, index, 1) })}
              >
                ↓
              </Button>
              <Button
                size="small"
                aria-label={t("settings.remove")}
                title={t("settings.remove")}
                onClick={() => save({ shown: shown.filter((other) => other !== kind) })}
              >
                ✕
              </Button>
            </li>
          ))}
          {shown.length === 0 && <li className={styles.empty}>{t("settings.widgets.none")}</li>}
        </ul>
        {hidden.length > 0 && (
          <div className={styles.add}>
            {hidden.map((kind) => (
              <Button key={kind} onClick={() => save({ shown: [...shown, kind] })}>
                + {t(`settings.widgets.${kind}`)}
              </Button>
            ))}
          </div>
        )}
        <p className={styles.note}>{t(inSidebar ? "settings.widgets.hintSidebar" : "settings.widgets.hint")}</p>
      </Card>

      {shown.includes("weather") && (
        <Card>
          <h3 className={styles.subTitle}>{t("settings.widgets.weather")}</h3>
          <Field label={t("settings.widgets.city")}>
            <TextInput
              // No city yet: typing starts one right away.
              autoFocus={!place}
              value={query}
              placeholder={place?.name ?? t("settings.widgets.cityPlaceholder")}
              onChange={(event) => setQuery(event.target.value)}
            />
          </Field>
          {failed && <p className={styles.note}>{t("settings.widgets.searchError")}</p>}
          {results && !failed && (
            <ul className={styles.list}>
              {results.map((result) => (
                <li key={`${result.latitude},${result.longitude}`} className={styles.item}>
                  <span className={styles.itemName}>{result.name}</span>
                  <Button size="small" onClick={() => choose(result)}>
                    {t("settings.widgets.choose")}
                  </Button>
                </li>
              ))}
              {results.length === 0 && <li className={styles.empty}>{t("settings.widgets.noResult")}</li>}
            </ul>
          )}
          <p className={styles.note}>{t("settings.widgets.privacy")}</p>
        </Card>
      )}

      {shown.includes("system") && (
        <Card>
          <h3 className={styles.subTitle}>{t("settings.widgets.meters")}</h3>
          <ul className={styles.list}>
            {meters.map((meter, index) => (
              <li key={meter} className={styles.item}>
                <span className={styles.itemName}>{t(`settings.widgets.meter.${meter}`)}</span>
                <Button
                  size="small"
                  disabled={index === 0}
                  aria-label={t("settings.moveUp")}
                  title={t("settings.moveUp")}
                  onClick={() => save({ meters: swap(meters, index, -1) })}
                >
                  ↑
                </Button>
                <Button
                  size="small"
                  disabled={index === meters.length - 1}
                  aria-label={t("settings.moveDown")}
                  title={t("settings.moveDown")}
                  onClick={() => save({ meters: swap(meters, index, 1) })}
                >
                  ↓
                </Button>
                <Button
                  size="small"
                  // The widget keeps at least one figure.
                  disabled={meters.length === 1}
                  aria-label={t("settings.remove")}
                  title={t("settings.remove")}
                  onClick={() => save({ meters: meters.filter((other) => other !== meter) })}
                >
                  ✕
                </Button>
              </li>
            ))}
          </ul>
          {spareMeters.length > 0 && (
            <div className={styles.add}>
              {spareMeters.map((meter) => (
                <Button key={meter} onClick={() => save({ meters: [...meters, meter] })}>
                  + {t(`settings.widgets.meter.${meter}`)}
                </Button>
              ))}
            </div>
          )}
          {meters.includes("disk") && (
            <Field label={t("settings.widgets.disk")}>
              <Select
                value={disk ?? ""}
                onChange={(event) => save({ disk: event.target.value || null })}
              >
                <option value="">{t("settings.widgets.diskWindows")}</option>
                {/* A drive set by hand, or unplugged since, stays in the list. */}
                {[...new Set([...drives, ...(disk ? [disk] : [])])].map((drive) => (
                  <option key={drive} value={drive}>
                    {drive}
                  </option>
                ))}
              </Select>
            </Field>
          )}
          <p className={styles.note}>{t("settings.widgets.metersHint", { count: MOST_METERS })}</p>
        </Card>
      )}

      {shown.includes("timer") && (
        <Card>
          <h3 className={styles.subTitle}>{t("settings.widgets.timer")}</h3>
          <Field label={t("settings.widgets.duration")}>
            <Select
              value={timer.minutes}
              onChange={(event) => save({ timer: { ...timer, minutes: Number(event.target.value) } })}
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
              onChange={(sound) => save({ timer: { ...timer, sound } })}
            />
          </Field>
        </Card>
      )}
    </>
  );
}
