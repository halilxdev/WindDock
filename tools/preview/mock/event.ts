// Nothing changes by itself in the preview; a shot may send an event with `__emit`.
type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Set<Handler>>();

export async function listen(event: string, handler: Handler): Promise<() => void> {
  const set = handlers.get(event) ?? new Set();
  handlers.set(event, set.add(handler));
  return () => set.delete(handler);
}

(window as unknown as { __emit: unknown }).__emit = (event: string, payload: unknown) =>
  handlers.get(event)?.forEach((handler) => handler({ payload }));
