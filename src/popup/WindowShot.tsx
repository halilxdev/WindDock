import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { previewZoom } from "./previewZoom";
import styles from "./WindowShot.module.css";

/** How often the picture of a window is taken again, in milliseconds. */
const REFRESH_MS = 1000;

/** The last picture of each window, shown at once when a preview opens again. */
const lastShots = new Map<number, string>();

/**
 * The picture of a window, filling its box (cropped, never distorted) with rounded corners.
 * Taken by the backend (`shots.rs`) and refreshed while shown; the last picture stays until
 * the next one arrives, so it never blinks.
 */
export function WindowShot({ id }: { id: number }) {
  const box = useRef<HTMLDivElement>(null);
  const [shot, setShot] = useState<string | null>(() => lastShots.get(id) ?? null);
  const [zoom, setZoom] = useState(1);

  useEffect(() => {
    let alive = true;
    let timer: number | undefined;
    const take = async () => {
      const node = box.current;
      const cssWidth = node?.getBoundingClientRect().width ?? 0;
      // A hidden box (width 0) is not worth a picture.
      if (node && cssWidth > 0) {
        setZoom(previewZoom(node));
        // 1.5x the box width in device pixels: sharp without sending a full-size window.
        const width = Math.ceil(cssWidth * window.devicePixelRatio * 1.5);
        const next = await invoke<string | null>("capture_window", { id, maxWidth: width }).catch(() => null);
        if (next) lastShots.set(id, next);
        if (alive && next) setShot(next);
      }
      if (alive) timer = window.setTimeout(take, REFRESH_MS);
    };
    void take();
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [id]);

  return (
    <div ref={box} className={styles.box}>
      {shot && <img className={styles.shot} src={shot} style={{ scale: zoom }} alt="" draggable={false} />}
    </div>
  );
}
