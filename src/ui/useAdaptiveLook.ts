import { invoke } from "@tauri-apps/api/core";
import { useEffect, type RefObject } from "react";
import type { Wallpaper } from "../types";
import { lookOf, paletteOf } from "./palette";

/** How often the desktop is looked at again, for a slideshow or a new wallpaper (ms). */
const POLL_MS = 15_000;
/** The picture is read this small: enough for its colours. */
const WIDTH = 48;
const HEIGHT = 27;

/** The pixels of a picture, scaled down; null if the page cannot read it. */
async function pixelsOf(source: string): Promise<Uint8ClampedArray | null> {
  const image = new Image();
  image.src = source;
  try {
    await image.decode();
  } catch {
    return null;
  }
  const canvas = document.createElement("canvas");
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const context = canvas.getContext("2d", { willReadFrequently: true });
  context?.drawImage(image, 0, 0, WIDTH, HEIGHT);
  return context?.getImageData(0, 0, WIDTH, HEIGHT).data ?? null;
}

/** One pixel of `#rrggbb`: a desktop without a picture. */
const plain = (color: string) => [1, 3, 5].map((at) => parseInt(color.slice(at, at + 2), 16)).concat(255);

/**
 * With a theme that sets `--bar-adaptive: wallpaper`, the element (a dock, the widgets) takes
 * its colours from the wallpaper of its own monitor, and follows it when it changes.
 */
export function useAdaptiveLook(ref: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    let alive = true;
    let key: string | null = null;
    let applied: string[] = [];
    let busy = false;

    const clear = () => {
      applied.forEach((name) => element.style.removeProperty(name));
      applied = [];
      key = null;
    };
    const wanted = () => getComputedStyle(element).getPropertyValue("--bar-adaptive").trim() === "wallpaper";
    const refresh = async () => {
      if (!wanted()) return clear();
      if (busy) return;
      busy = true;
      try {
        const desktop = await invoke<Wallpaper | null>("wallpaper", { known: key });
        if (!alive || !desktop || desktop.key === key) return;
        const pixels = desktop.image ? await pixelsOf(desktop.image) : null;
        // The theme may have changed while the picture was read.
        if (!alive || !wanted()) return;
        const look = lookOf(paletteOf(pixels ?? plain(desktop.color)));
        for (const [name, value] of Object.entries(look)) element.style.setProperty(name, value);
        applied = Object.keys(look);
        key = desktop.key;
      } finally {
        busy = false;
      }
    };

    void refresh();
    const timer = window.setInterval(() => void refresh(), POLL_MS);
    // The theme (variables set on the root) arrives after the page, and changes.
    const themed = new MutationObserver(() => void refresh());
    themed.observe(document.documentElement, { attributes: true, attributeFilter: ["style"] });
    return () => {
      alive = false;
      window.clearInterval(timer);
      themed.disconnect();
      clear();
    };
  }, [ref]);
}
