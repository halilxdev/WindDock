import { useLayoutEffect, useRef, type RefObject } from "react";

/** Duration (ms) and easing of the slide of an app that makes room, or takes a place. */
const SLIDE_MS = 260;
const SLIDE_EASING = "cubic-bezier(0.2, 0.9, 0.25, 1.05)";
/** Duration (ms) of the departure of an app. */
const LEAVE_MS = 220;

/** Where an item was at the last render, and its element. */
interface Place {
  node: HTMLElement;
  left: number;
  top: number;
}

/**
 * A removed item leaves: a copy of it (React has removed the original) takes its place and
 * shrinks away, so that the others close the gap smoothly.
 */
function leave(container: HTMLElement, node: HTMLElement, next: Element | null) {
  const ghost = node.cloneNode(true) as HTMLElement;
  // Not an item any more: nothing must count it, drag it or name it.
  for (const name of ["data-key", "data-launching", "data-dragging", "title", "aria-label"]) {
    ghost.removeAttribute(name);
  }
  ghost.inert = true;
  Object.assign(ghost.style, { transform: "none", justifyContent: "center", minWidth: "0" });
  container.insertBefore(ghost, next);
  const gap = parseFloat(getComputedStyle(container).columnGap) || 0;
  const away = ghost.animate(
    [
      { width: `${ghost.offsetWidth}px`, marginRight: "0px", opacity: 1, scale: "1" },
      { width: "0px", marginRight: `${-gap}px`, opacity: 0, scale: "0.4" },
    ],
    { duration: LEAVE_MS, easing: "ease-out", fill: "forwards" },
  );
  away.onfinish = () => ghost.remove();
  away.oncancel = () => ghost.remove();
}

/**
 * Animates the `[data-key]` children of `list` whenever their place changes (an app is dragged
 * over them, a window opens or closes): each one starts from where it was and glides to where it
 * is now (the "FLIP" technique). `skip` is the one the pointer is holding: it follows the pointer.
 * With `present` (the keys that still exist, shown or not), a removed item also shrinks away.
 * `list` must be positioned, so that moving the list itself animates nothing.
 */
export function useSlide(list: RefObject<HTMLDivElement | null>, skip: string | undefined, present?: string[]) {
  const before = useRef<Map<string, Place> | null>(null);

  // Runs after every render: positions are cheap to read.
  useLayoutEffect(() => {
    const container = list.current;
    // Not displayed: there are no positions, and nothing to glide from when it comes back.
    if (!container || container.getClientRects().length === 0) {
      before.current = null;
      return;
    }
    const now = new Map<string, Place>();
    const items = [...container.querySelectorAll<HTMLElement>("[data-key]")];
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    // First the departures: with their copies in place, the others have not moved yet.
    if (present && !reduce && before.current) {
      const keys = [...before.current.keys()];
      keys.forEach((key, index) => {
        if (present.includes(key)) return;
        const next = items.find((item) => keys.indexOf(item.dataset.key as string) > index);
        const old = before.current?.get(key);
        // Past the last item: before the "more" button (copies on their way out are inert).
        if (old) leave(container, old.node, next ?? container.querySelector(":scope > :not([data-key], [inert])"));
      });
    }
    items.forEach((item) => {
      const key = item.dataset.key as string;
      // The offsets ignore transforms, so a running animation does not disturb them.
      const place = { node: item, left: item.offsetLeft, top: item.offsetTop };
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
