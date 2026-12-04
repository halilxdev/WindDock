import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef } from "react";
import type { PointerEvent } from "react";
import type { HoverRequest } from "../types";

/** Rest the pointer this long on an app before its preview comes up (ms). */
const OPEN_DELAY_MS = 450;
/** Moving to the next app within this time of leaving one skips the wait (ms). */
const SWITCH_WINDOW_MS = 600;
const SWITCH_DELAY_MS = 90;

let lastLeft = 0;

/** A CSS length of the theme, in pixels (`--name: 12px`), or a plain number. */
function themeNumber(name: string): number {
  return parseFloat(getComputedStyle(document.documentElement).getPropertyValue(name)) || 0;
}

/** Size of the preview for `count` windows: tiles in rows, as many columns as the theme allows. */
function previewSize(count: number): Pick<HoverRequest, "width" | "height"> {
  const columns = Math.max(1, Math.min(count, themeNumber("--hover-max-columns")));
  const rows = Math.ceil(count / columns);
  const gap = themeNumber("--hover-tile-gap");
  const padding = themeNumber("--hover-padding");
  const tileWidth = themeNumber("--hover-tile-width");
  const tileHeight =
    themeNumber("--hover-card-padding") + themeNumber("--hover-preview-height") + themeNumber("--hover-footer-height");
  return {
    width: padding * 2 + columns * tileWidth + (columns - 1) * gap,
    height: padding * 2 + rows * tileHeight + (rows - 1) * gap,
  };
}

/**
 * The preview of an app's windows, over its dock button once the pointer has rested on it.
 * Returns the pointer handlers of the button. The backend closes the preview when the mouse
 * leaves it.
 */
export function useHoverPreview(key: string, windowCount: number, enabled: boolean) {
  const timer = useRef<number | undefined>(undefined);
  const cancel = () => globalThis.clearTimeout(timer.current);
  useEffect(() => cancel, []);

  const onPointerEnter = (event: PointerEvent<HTMLElement>) => {
    cancel();
    // Nothing to preview, a button held (a drag), or the preview is off for this dock.
    if (!enabled || windowCount === 0 || event.buttons !== 0) return;
    const button = event.currentTarget;
    const delay = performance.now() - lastLeft < SWITCH_WINDOW_MS ? SWITCH_DELAY_MS : OPEN_DELAY_MS;
    timer.current = globalThis.setTimeout(() => {
      const rect = button.getBoundingClientRect();
      const request: HoverRequest = {
        key,
        anchor_x: rect.left + rect.width / 2,
        button_width: rect.width,
        ...previewSize(windowCount),
      };
      void invoke("show_hover_preview", { request });
    }, delay);
  };

  const onPointerLeave = () => {
    cancel();
    lastLeft = performance.now();
  };

  return { onPointerEnter, onPointerLeave };
}
