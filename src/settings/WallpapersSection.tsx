import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Card } from "../ui/Card";
import { Field } from "../ui/Field";
import { cx } from "../ui/cx";
import type { ImportedWallpaper, SettingsMonitor, WallpaperGallery, WallpaperMonitor } from "../types";
import { BUILT_IN, momentOf } from "../wallpapers/catalog";
import { applyWallpaper, draw } from "../wallpapers/render";
import styles from "./WallpapersSection.module.css";

const ALL = "all";
/** Long side of a thumbnail, in pixels. */
const THUMBNAIL = 640;
/** What the backend answers when it cannot go on, and the message of each. */
const PROBLEMS = { "no-way-back": "noWayBack", "too-big": "tooBig", "not-a-picture": "notAPicture" };

/** Thumbnails already drawn, by source and size. */
const drawn = new Map<string, Promise<HTMLCanvasElement>>();
let queue: Promise<unknown> = Promise.resolve();

/** The same drawing as on the monitor, small. One at a time, with a breath between two, so that
 *  the page stays responsive. */
function thumbnail(source: string, monitor: WallpaperMonitor, picture?: string) {
  const scale = THUMBNAIL / Math.max(monitor.width, monitor.height);
  const width = Math.round(monitor.width * scale);
  const height = Math.round(monitor.height * scale);
  const moment = momentOf(source);
  const key = `${source} ${width}x${height} ${moment}`;
  let result = drawn.get(key);
  if (!result) {
    result = queue
      .then(() => new Promise((done) => requestAnimationFrame(done)))
      .then(() => draw(source, width, height, picture, moment));
    queue = result.catch(() => drawn.delete(key));
    drawn.set(key, result);
  }
  return result;
}

/** One screen of a card, showing the wallpaper composed for its shape. */
function Screen({ source, monitor, picture }: { source: string; monitor: WallpaperMonitor; picture?: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [ready, setReady] = useState(false);
  const { width, height } = monitor;

  useEffect(() => {
    let alive = true;
    thumbnail(source, monitor, picture)
      .then((image) => {
        const target = ref.current;
        if (!alive || !target) return;
        target.width = image.width;
        target.height = image.height;
        target.getContext("2d")?.drawImage(image, 0, 0);
        setReady(true);
      })
      .catch(console.error);
    return () => {
      alive = false;
    };
    // The monitor matters by its size only.
  }, [source, width, height, picture]);

  return (
    <canvas
      ref={ref}
      className={styles.screen}
      data-ready={ready || undefined}
      style={{ "--screen-width": width, "--screen-height": height } as CSSProperties}
    />
  );
}

/** The Wallpapers page: a built-in wallpaper or one's own picture, for every screen or one of
 *  them, each drawn at the size of its screen; and the way back. */
export function WallpapersSection({ monitors }: { monitors: SettingsMonitor[] }) {
  const { t } = useTranslation();
  const [gallery, setGallery] = useState<WallpaperGallery | null>(null);
  const [target, setTarget] = useState(ALL);
  const [custom, setCustom] = useState<ImportedWallpaper | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const report = useCallback(
    (err: unknown) => {
      const text = String(err);
      const known = Object.entries(PROBLEMS).find(([code]) => text.startsWith(code));
      setProblem(
        known ? t(`settings.wallpapers.${known[1]}`) : t("settings.wallpapers.error", { error: text }),
      );
    },
    [t],
  );

  const refresh = useCallback(
    () => invoke<WallpaperGallery>("wallpaper_gallery").then(setGallery).catch(report),
    [report],
  );

  useEffect(() => {
    void refresh();
    const changed = listen("wallpaper-changed", () => void refresh());
    // It may have been changed in Windows meanwhile.
    const back = () => void refresh();
    window.addEventListener("focus", back);
    return () => {
      window.removeEventListener("focus", back);
      void changed.then((off) => off());
    };
  }, [refresh]);

  // A picture of the user's already in place is shown among the choices.
  const imported = gallery?.monitors.find((monitor) => monitor.source?.startsWith("custom:"))?.source;
  useEffect(() => {
    if (!imported || custom) return;
    invoke<string>("custom_wallpaper", { source: imported })
      .then((image) => setCustom({ source: imported, image }))
      .catch(console.error);
  }, [imported, custom]);

  if (!gallery) return problem ? <p className={styles.problem}>{problem}</p> : null;

  const targets =
    target === ALL ? gallery.monitors : gallery.monitors.filter((monitor) => monitor.id === target);
  // The shape of the cards: a desk with its screens side by side, or the one chosen.
  const shape = targets.length > 1 ? "desk" : targets[0]?.height > targets[0]?.width ? "tall" : "wide";
  // The desk keeps the true proportions between screens.
  const tallest = Math.max(...targets.map((monitor) => monitor.height), 1);
  const across = targets.reduce((sum, monitor) => sum + monitor.width, 0) || 1;

  const choose = async (source: string, picture?: string) => {
    setBusy(source);
    setProblem(null);
    try {
      for (const monitor of targets) await applyWallpaper(source, monitor, picture);
    } catch (err) {
      report(err);
    }
    await refresh();
    setBusy(null);
  };

  const importPicture = async () => {
    setProblem(null);
    try {
      const picture = await invoke<ImportedWallpaper | null>("import_wallpaper", {
        title: t("settings.wallpapers.importTitle"),
        filterLabel: t("settings.wallpapers.filter"),
      });
      if (!picture) return;
      setCustom(picture);
      await choose(picture.source, picture.image);
    } catch (err) {
      report(err);
    }
  };

  const restore = async () => {
    setBusy("restore");
    setProblem(null);
    await invoke("restore_wallpapers").catch(report);
    await refresh();
    setBusy(null);
  };

  const choices = [
    ...(custom
      ? [{ source: custom.source, label: t("settings.wallpapers.mine"), picture: custom.image, living: false }]
      : []),
    ...BUILT_IN.map(({ id, living }, index) => ({
      source: `builtin:${id}`,
      label: t([`settings.wallpapers.names.${id}`, "settings.wallpapers.untitled"], { number: index + 1 }),
      picture: undefined,
      living,
    })),
  ];

  return (
    <>
      {gallery.monitors.length > 1 && (
        <div className={styles.targets} role="radiogroup" aria-label={t("settings.wallpapers.target")}>
          {[ALL, ...gallery.monitors.map((monitor) => monitor.id)].map((id) => (
            <button
              key={id}
              type="button"
              role="radio"
              aria-checked={target === id}
              className={styles.target}
              onClick={() => setTarget(id)}
            >
              {id === ALL
                ? t("settings.wallpapers.all")
                : t("settings.monitor", { number: monitors.findIndex((monitor) => monitor.id === id) + 1 })}
            </button>
          ))}
        </div>
      )}
      <p className={styles.lead}>{t("settings.wallpapers.sized")}</p>
      {gallery.slideshow && <p className={styles.lead}>{t("settings.wallpapers.slideshow")}</p>}
      {problem && <p className={styles.problem}>{problem}</p>}

      <div
        className={styles.gallery}
        data-shape={shape}
        style={{ "--desk-tallest": tallest, "--desk-across": across } as CSSProperties}
      >
        {choices.map(({ source, label, picture, living }, index) => (
          <button
            key={source}
            type="button"
            className={styles.card}
            style={{ "--index": index } as CSSProperties}
            aria-pressed={targets.every((monitor) => monitor.source === source)}
            aria-busy={busy === source}
            disabled={busy !== null}
            onClick={() => void choose(source, picture)}
          >
            <span className={styles.desk}>
              {targets.map((monitor) => (
                <Screen key={monitor.id} source={source} monitor={monitor} picture={picture} />
              ))}
            </span>
            <span className={styles.name}>
              {busy === source ? t("settings.wallpapers.applying") : label}
              {living && <span className={styles.living}>{t("settings.wallpapers.living")}</span>}
            </span>
          </button>
        ))}
        <button
          type="button"
          className={cx(styles.card, styles.add)}
          style={{ "--index": choices.length } as CSSProperties}
          disabled={busy !== null}
          onClick={() => void importPicture()}
        >
          <span className={styles.plus} aria-hidden="true">
            +
          </span>
          {t("settings.wallpapers.import")}
        </button>
      </div>

      <div className={styles.after}>
        <Card>
          <Field
            as="div"
            label={t("settings.wallpapers.before")}
            hint={t(gallery.can_restore ? "settings.wallpapers.beforeKept" : "settings.wallpapers.beforeSame")}
          >
            <Button disabled={!gallery.can_restore || busy !== null} onClick={() => void restore()}>
              {t("settings.wallpapers.restore")}
            </Button>
          </Field>
          <Field as="div" label={t("settings.wallpapers.windows")} hint={t("settings.wallpapers.windowsHint")}>
            <Button
              onClick={() => void invoke("open_target", { target: "ms-settings:personalization-background" })}
            >
              {t("settings.openAction")}
            </Button>
          </Field>
        </Card>
      </div>
    </>
  );
}
