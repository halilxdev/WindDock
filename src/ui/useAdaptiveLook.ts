import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useLayoutEffect, type RefObject } from "react";
import type { Wallpaper } from "../types";
import { daylight, lookOf, paletteOf } from "./palette";

/** How often the desktop and the time are looked at again (ms). */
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

/** The last look worked out in this window, kept while the window lives: an element that comes
 *  back (the popup, rebuilt at each opening) takes it at once, before it is painted, instead of
 *  showing the theme's colours first and reading the wallpaper again. */
let remembered: { key: string; look: Record<string, string> } | null = null;

/** One pixel of `#rrggbb`: a desktop without a picture. */
const plain = (color: string) => [1, 3, 5].map((at) => parseInt(color.slice(at, at + 2), 16)).concat(255);

/**
 * With a theme that sets `--bar-adaptive`, the element (a dock, the widgets, the popups) takes
 * its colours from the wallpaper of its own monitor (`wallpaper`) or from the time of day
 * (`daytime`), and follows them as they change. `revision` names the element when it is
 * rebuilt in place (the popup at each opening).
 */
export function useAdaptiveLook(ref: RefObject<HTMLElement | null>, revision?: unknown) {
  useLayoutEffect(() => {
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
    const mode = () => getComputedStyle(element).getPropertyValue("--bar-adaptive").trim();
    const apply = (look: Record<string, string>, next: string) => {
      for (const [name, value] of Object.entries(look)) element.style.setProperty(name, value);
      applied = Object.keys(look);
      key = next;
      remembered = { key: next, look };
    };
    const refresh = async () => {
      const wanted = mode();
      if (wanted === "daytime") {
        const now = new Date();
        const minutes = now.getHours() * 60 + now.getMinutes();
        if (key !== `day:${minutes}`) apply(lookOf(daylight(minutes)), `day:${minutes}`);
        return;
      }
      if (wanted !== "wallpaper") return clear();
      if (busy) return;
      busy = true;
      try {
        const desktop = await invoke<Wallpaper | null>("wallpaper", { known: key });
        if (!alive || !desktop || desktop.key === key) return;
        const pixels = desktop.image ? await pixelsOf(desktop.image) : null;
        // The theme may have changed while the picture was read.
        if (!alive || mode() !== "wallpaper") return;
        apply(lookOf(paletteOf(pixels ?? plain(desktop.color))), desktop.key);
      } finally {
        busy = false;
      }
    };

    // Before the first paint: the colours of the last time (checked again just below).
    const wanted = mode();
    if (remembered && (wanted === "wallpaper") === !remembered.key.startsWith("day:") && wanted !== "") {
      apply(remembered.look, remembered.key);
    }
    void refresh();
    const timer = window.setInterval(() => void refresh(), POLL_MS);
    // The theme (variables set on the root) arrives after the page, and changes.
    const themed = new MutationObserver(() => void refresh());
    themed.observe(document.documentElement, { attributes: true, attributeFilter: ["style"] });
    // A wallpaper chosen in the settings is followed at once.
    const chosen = listen("wallpaper-changed", () => void refresh());
    return () => {
      alive = false;
      void chosen.then((off) => off());
      window.clearInterval(timer);
      themed.disconnect();
      clear();
    };
  }, [ref, revision]);
}
