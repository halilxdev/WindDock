import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, type RefObject } from "react";
import type { GlassPlate } from "../types";

/** Frames without a change after which the following rests. */
const SETTLED_FRAMES = 20;

/** The glass of `element` as it is drawn right now, or `null` without blur. */
function plateOf(element: HTMLElement): GlassPlate | null {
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
    opacity: Number(style.opacity),
    saturation: parseFloat(style.getPropertyValue("--bar-glass-saturation")) || 1,
  };
}

/**
 * Keeps Windows' blur behind the element (see `glass.rs`), following it frame by frame while it
 * moves or fades. The element carries `data-glass` while the blur is on, for a lighter tint; a
 * theme with `--bar-blur: none` has none.
 */
export function useGlass(ref: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    let frame = 0;
    let still = 0;
    let sent = "";
    const send = () => {
      const plate = plateOf(element);
      const key = JSON.stringify(plate);
      if (key === sent) return false;
      sent = key;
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
    wake();
    return () => {
      cancelAnimationFrame(frame);
      resized.disconnect();
      changed.disconnect();
      motions.forEach((name) => element.removeEventListener(name, wake));
      window.removeEventListener("resize", wake);
      scale?.removeEventListener("change", rescaled);
      void unlisten.then((off) => off());
    };
  }, [ref]);
}
