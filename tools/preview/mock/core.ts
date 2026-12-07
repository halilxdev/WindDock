import { answer } from "./backend";

export async function invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  return answer(command, args) as T;
}
