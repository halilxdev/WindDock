import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, type RefObject } from "react";
import type { GlassPlate } from "../types";

/** Frames without a change after which the following rests. */
const SETTLED_FRAMES = 20;

/** A number written in a theme variable of `style`, or `fallback`. */
function number(style: CSSStyleDeclaration, name: string, fallback: number): number {
  const value = parseFloat(style.getPropertyValue(name));
  return Number.isFinite(value) ? value : fallback;
}

/** The glass of `element` as it is drawn right now, or `null` without blur. */
function plateOf(element: HTMLElement, hiddenDock: boolean): GlassPlate | null {
  const style = getComputedStyle(element);
  if (style.getPropertyValue("--bar-blur").trim() === "none") return null;
  // With the transforms: the entrance and the hidden dock move and shrink the glass.
  const rect = element.getBoundingClientRect();
  const scale = window.devicePixelRatio;
  const shrink = element.offsetWidth > 0 ? rect.width / element.offsetWidth : 1;
  const corner = style.borderTopLeftRadius;
  const radius = corner.endsWith("%") ? (parseFloat(corner) / 100) * element.offsetHeight : parseFloat(corner);
  return {
    x: rect.left * scale,
    y: rect.top * scale,
    width: rect.width * scale,
    height: rect.height * scale,
    // As CSS draws it: never more than half a side.
    radius: Math.min((radius || 0) * shrink, rect.height / 2, rect.width / 2) * scale,
    opacity: Number(style.opacity) * number(style, "--bar-glass-strength", 1),
    saturation: number(style, "--bar-glass-saturation", 1),
    feather: number(style, "--bar-glass-feather", 0) * shrink * scale,
    desktop_only: hiddenDock && style.getPropertyValue("--bar-glass-over-apps").trim() === "off",
  };
}

/**
 * Keeps Windows' blur behind the element (see `glass.rs`), following it frame by frame while it
 * moves or fades. The element carries `data-glass` while the blur is on, for a lighter tint; a
 * theme with `--bar-blur: none` has none, and one with `--bar-glass-over-apps: off` has none
 * while a hidden dock (`hiddenDock`) is out over an app window.
 */
export function useGlass(ref: RefObject<HTMLElement | null>, hiddenDock = false) {
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    let frame = 0;
    let still = 0;
    let sent = "";
    let desktopOnly = false;
    const send = () => {
      const plate = plateOf(element, hiddenDock);
      const key = JSON.stringify(plate);
      if (key === sent) return false;
      sent = key;
      desktopOnly = plate?.desktop_only ?? false;
      void invoke<boolean>("set_glass", { plate })
        .then((on) => element.toggleAttribute("data-glass", on))
        .catch(() => element.removeAttribute("data-glass"));
      return true;
    };
    const follow = () => {
      still = send() ? 0 : still + 1;
      frame = still < SETTLED_FRAMES ? requestAnimationFrame(follow) : 0;
    };
    const wake = () => {
      still = 0;
      if (!frame) frame = requestAnimationFrame(follow);
    };

    const resized = new ResizeObserver(wake);
    resized.observe(element);
    // Its states (not the pointer light, which rewrites its style), and the theme (variables
    // set on the root).
    const changed = new MutationObserver(wake);
    changed.observe(element, {
      attributes: true,
      attributeFilter: ["data-hidden", "data-orientation", "data-compact"],
    });
    changed.observe(document.documentElement, { attributes: true, attributeFilter: ["style"] });
    const motions = ["transitionrun", "animationstart"] as const;
    motions.forEach((name) => element.addEventListener(name, wake));
    window.addEventListener("resize", wake);
    // The display scale changed: the same size in CSS pixels, another one on screen.
    let scale: MediaQueryList | undefined;
    const watchScale = () => {
      scale?.removeEventListener("change", rescaled);
      scale = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      scale.addEventListener("change", rescaled);
    };
    const rescaled = () => {
      watchScale();
      wake();
    };
    watchScale();
    // Windows' "Transparency effects" was switched.
    const unlisten = listen("glass-changed", () => {
      sent = "";
      wake();
    });
    // A window opened or came forward under it: ask again whether the desktop is still there.
    const windows = listen("windows-changed", () => {
      if (!desktopOnly) return;
      sent = "";
      wake();
    });
    wake();
    return () => {
      cancelAnimationFrame(frame);
      resized.disconnect();
      changed.disconnect();
      motions.forEach((name) => element.removeEventListener(name, wake));
      window.removeEventListener("resize", wake);
      scale?.removeEventListener("change", rescaled);
      void unlisten.then((off) => off());
      void windows.then((off) => off());
    };
  }, [ref, hiddenDock]);
}
