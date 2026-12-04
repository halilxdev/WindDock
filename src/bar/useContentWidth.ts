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
    const report = () => {
      void invoke("set_bar_width", { width: element.getBoundingClientRect().width });
    };
    const observer = new ResizeObserver(report);
    observer.observe(element);
    report();
    return () => observer.disconnect();
  }, []);

  return ref;
}
