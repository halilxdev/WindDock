// Nothing changes in the preview: listeners are accepted and never called.
export async function listen(_event: string, _handler: unknown): Promise<() => void> {
  return () => {};
}
