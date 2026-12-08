import { answer } from "./backend";

export async function invoke<T>(
  command: string,
  args: Record<string, unknown> = {},
  options?: { headers: Record<string, string> },
): Promise<T> {
  return answer(command, args, options?.headers ?? {}) as T;
}
