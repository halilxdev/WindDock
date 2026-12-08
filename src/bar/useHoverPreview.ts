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

/** Size of the label naming an app: its name in the popup font, with its padding. */
function labelSize(name: string): Pick<HoverRequest, "width" | "height"> {
  const style = getComputedStyle(document.documentElement);
  const context = document.createElement("canvas").getContext("2d");
  if (context) context.font = `${style.getPropertyValue("--popup-font-size")} ${style.getPropertyValue("--font-family")}`;
  const text = context?.measureText(name).width ?? 0;
  // Two pixels for the border, two to spare: a name must not be cut by rounding.
  const width = Math.ceil(text + 2 * themeNumber("--hover-label-padding")) + 4;
  return { width: Math.min(width, themeNumber("--hover-label-max-width")), height: themeNumber("--hover-label-height") };
}

/** Shows `name` in the hover window, over `button`: an app without windows, the volume. */
export function showLabel(button: Element, key: string, name: string) {
  const rect = button.getBoundingClientRect();
  const request: HoverRequest = {
    key,
    anchor_x: rect.left + rect.width / 2,
    button_width: rect.width,
    name,
    ...labelSize(name),
  };
  void invoke("show_hover_preview", { request });
}

/**
 * Over a dock button once the pointer has rested on it: the preview of the app's windows, or its
 * name if it has none. Returns the pointer handlers of the button. The backend closes it when the
 * mouse leaves.
 */
export function useHoverPreview(key: string, name: string, windowCount: number, enabled: boolean) {
  const timer = useRef<number | undefined>(undefined);
  const cancel = () => globalThis.clearTimeout(timer.current);
  useEffect(() => cancel, []);

  const onPointerEnter = (event: PointerEvent<HTMLElement>) => {
    cancel();
    // A button held (a drag), or the preview is off for this dock.
    if (!enabled || event.buttons !== 0) return;
    const button = event.currentTarget;
    const delay = performance.now() - lastLeft < SWITCH_WINDOW_MS ? SWITCH_DELAY_MS : OPEN_DELAY_MS;
    timer.current = globalThis.setTimeout(() => {
      if (windowCount === 0) return showLabel(button, key, name);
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
