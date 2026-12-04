import { useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";

/**
 * Reports the width of the element to the backend, which sizes the floating dock window
 * to hug its content. Returns the ref to put on the element.
 */
export function useContentWidth<T extends HTMLElement>() {
  const ref = useRef<T>(null);

  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    // The layout width, never `getBoundingClientRect()`: that one includes the transform, so a
    // dock caught shrunk by its enter or exit animation (or enlarged by a hover) would give the
    // window the wrong width, and the dock would then be cut at the edge of its window.
    const send = (width: number) => void invoke("set_bar_width", { width });
    const observer = new ResizeObserver((entries) => {
      const box = entries[entries.length - 1]?.borderBoxSize?.[0];
      send(box ? box.inlineSize : element.offsetWidth);
    });
    observer.observe(element, { box: "border-box" });
    send(element.offsetWidth);
    return () => observer.disconnect();
  }, []);

  return ref;
}
