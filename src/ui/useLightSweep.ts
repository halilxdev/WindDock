import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, type RefObject } from "react";
import type { UiSettings } from "../types";

/**
 * A band of light crosses the glass once when the dock (or the widgets) appears, and each time
 * the theme changes: `data-sweep` plays the `dock-sweep` animation of Bar.module.css.
 */
export function useLightSweep(ref: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const element = ref.current;
    if (!element || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let alive = true;
    let theme: string | null = null;
    const sweep = () => {
      element.removeAttribute("data-sweep");
      // Read the layout between the two, or the animation would not start again.
      void element.offsetWidth;
      element.setAttribute("data-sweep", "");
    };
    const done = (event: AnimationEvent) => {
      if (event.target === element && event.animationName.includes("sweep")) element.removeAttribute("data-sweep");
    };
    element.addEventListener("animationend", done);
    sweep();
    void invoke<UiSettings>("ui_settings").then((settings) => {
      if (alive && settings) theme ??= settings.theme;
    });
    const unlisten = listen<UiSettings>("ui-settings", (event) => {
      if (theme !== null && event.payload.theme !== theme) sweep();
      theme = event.payload.theme;
    });
    return () => {
      alive = false;
      element.removeEventListener("animationend", done);
      element.removeAttribute("data-sweep");
      void unlisten.then((off) => off());
    };
  }, [ref]);
}
