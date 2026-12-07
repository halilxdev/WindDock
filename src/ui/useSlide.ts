import { useLayoutEffect, useRef, type RefObject } from "react";

/** Duration (ms) and easing of the slide of an app that makes room, or takes a place. */
const SLIDE_MS = 260;
const SLIDE_EASING = "cubic-bezier(0.2, 0.9, 0.25, 1.05)";

/**
 * Animates the `[data-key]` children of `list` whenever their place changes (an app is dragged
 * over them, a window opens or closes): each one starts from where it was and glides to where it
 * is now (the "FLIP" technique). `skip` is the one the pointer is holding: it follows the pointer.
 * `list` must be positioned, so that moving the list itself animates nothing.
 */
export function useSlide(list: RefObject<HTMLDivElement | null>, skip: string | undefined) {
  const before = useRef<Map<string, { left: number; top: number }> | null>(null);

  // Runs after every render: positions are cheap to read.
  useLayoutEffect(() => {
    const container = list.current;
    // Not displayed: there are no positions, and nothing to glide from when it comes back.
    if (!container || container.getClientRects().length === 0) {
      before.current = null;
      return;
    }
    const now = new Map<string, { left: number; top: number }>();
    const items = container.querySelectorAll<HTMLElement>("[data-key]");
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    items.forEach((item) => {
      const key = item.dataset.key as string;
      // The offsets ignore transforms, so a running animation does not disturb them.
      const place = { left: item.offsetLeft, top: item.offsetTop };
      now.set(key, place);
      if (reduce || key === skip || !before.current) return;
      const old = before.current.get(key);
      if (old === undefined) {
        // A new app: it grows in.
        item.animate(
          [{ opacity: 0, transform: "scale(0.6)" }, { opacity: 1, transform: "scale(1)" }],
          { duration: SLIDE_MS, easing: SLIDE_EASING },
        );
      } else if (Math.abs(old.left - place.left) > 1 || Math.abs(old.top - place.top) > 1) {
        item.animate(
          [
            { transform: `translate(${old.left - place.left}px, ${old.top - place.top}px)` },
            { transform: "translate(0, 0)" },
          ],
          { duration: SLIDE_MS, easing: SLIDE_EASING },
        );
      }
    });
    before.current = now;
  });
}
