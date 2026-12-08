import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { WidgetContext } from "../types";
import { fetchWeather, tileSky, type Weather } from "./weather";
import { SkyIcon } from "./weatherIcons";
import { openDockMenu, openPopup } from "../bar/apps";
import { useDockVisible } from "../bar/useDockVisible";
import { useGlass } from "../ui/useGlass";
import { usePointerLight } from "../ui/usePointerLight";
import styles from "./WeatherWidget.module.css";

/** How often the weather is read again, in milliseconds (Open-Meteo updates every 15 min). */
const REFRESH_MS = 15 * 60 * 1000;
/** After a failure (offline at startup), the next try, in milliseconds. */
const RETRY_MS = 60 * 1000;
/** Pointer travel (on screen) under which a press is a click, not the start of a drag. */
const CLICK_SLOP = 4;

/** The widget context: asked once, then updated by the backend. */
function useWidgetContext(): WidgetContext | null {
  const [context, setContext] = useState<WidgetContext | null>(null);
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<WidgetContext>("widget-context", (event) =>
      setContext(event.payload),
    );
    void invoke<WidgetContext | null>("widget_context").then((initial) => initial && setContext(initial));
    return () => void unlisten.then((off) => off());
  }, []);
  return context;
}

/** The weather widget: sky, temperature, today's low and high (the city is in the tooltip). Dragged sideways
 *  like the dock (the backend moves the window); a click shows the forecast, or without a city opens
 *  the settings. */
export function WeatherWidget() {
  const { t } = useTranslation();
  const context = useWidgetContext();
  const place = context?.place ?? null;
  // Same enter and exit animation as the dock (the CSS of `.bar[data-hidden]`).
  const visible = useDockVisible(context?.auto_hide);
  const [weather, setWeather] = useState<Weather | null>(null);
  const [failed, setFailed] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  // Where the press started: the end of a drag also fires a click.
  const pressed = useRef(0);
  usePointerLight(root);
  useGlass(root, context?.auto_hide);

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

  // The window hugs the content, like the dock.
  useEffect(() => {
    const node = root.current;
    if (!node) return;
    const send = () => void invoke("set_widget_width", { width: node.offsetWidth });
    const observer = new ResizeObserver(send);
    observer.observe(node);
    send();
    return () => observer.disconnect();
  }, []);

  return (
    <div
      ref={root}
      className={styles.widget}
      data-orientation={context?.orientation}
      data-hidden={!visible || undefined}
      data-compact={context?.compact || undefined}
      title={place?.name}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        pressed.current = event.screenX;
        void invoke("start_widget_drag");
      }}
      onClick={(event) => {
        if (Math.abs(event.screenX - pressed.current) > CLICK_SLOP) return;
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
      }}
      onContextMenu={openDockMenu}
    >
      {!place ? (
        <>
          <span className={styles.tile} data-sky="partly">
            <SkyIcon className={styles.icon} sky="partly" isDay />
          </span>
          <span className={styles.hint}>{t("widget.weather.pickCity")}</span>
        </>
      ) : weather ? (
        <>
          <span className={styles.tile} data-sky={tileSky(weather)}>
            <SkyIcon className={styles.icon} sky={weather.sky} isDay={weather.isDay} />
          </span>
          <span className={styles.details}>
            <span className={styles.sky}>{t(`widget.weather.sky.${weather.sky}`)}</span>
            <span className={styles.temperature}>
              {t("widget.weather.degrees", { value: weather.temperature })}
              <span className={styles.meta}>{t("widget.weather.range", { min: weather.min, max: weather.max })}</span>
            </span>
          </span>
        </>
      ) : (
        <>
          <span className={styles.tile} data-sky="cloudy">
            <SkyIcon className={styles.icon} sky="cloudy" isDay />
          </span>
          {failed && <span className={styles.hint}>{t("widget.weather.unavailable")}</span>}
        </>
      )}
    </div>
  );
}
