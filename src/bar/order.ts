/** The order of the apps, shared by the docks and the Start screen. No imports: pure logic. */

/** `items` sorted by their place in `order`; those not in it keep their order, at the end. */
export function byOrder<T>(items: T[], key: (item: T) => string, order: string[]): T[] {
  const rank = (item: T) => {
    const index = order.indexOf(key(item));
    return index < 0 ? Number.MAX_SAFE_INTEGER : index;
  };
  // `sort` is stable: equal ranks keep their order.
  return [...items].sort((a, b) => rank(a) - rank(b));
}

/**
 * The dock order once some apps (the pinned ones) were put in the order `keys`: they take, in
 * that order, the places they held; the other apps stay where they are.
 */
export function mergeOrder(order: string[], keys: string[]): string[] {
  const moved = new Set(keys);
  const all = [...order, ...keys.filter((key) => !order.includes(key))];
  let next = 0;
  return all.map((key) => (moved.has(key) ? keys[next++] : key));
}

/** Index of the slot closest to `point`. */
export function nearestSlot(slots: { x: number; y: number }[], point: { x: number; y: number }): number {
  let best = 0;
  let bestDistance = Number.POSITIVE_INFINITY;
  slots.forEach((slot, index) => {
    const distance = Math.hypot(slot.x - point.x, slot.y - point.y);
    if (distance < bestDistance) {
      best = index;
      bestDistance = distance;
    }
  });
  return best;
}
