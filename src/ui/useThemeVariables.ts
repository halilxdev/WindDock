import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

export type Variables = Record<string, string>;

/** The variables of every theme, read again when a theme file changes (the editor saves). */
export function useThemeVariables(names: string[]) {
  const [variables, setVariables] = useState<Record<string, Variables>>({});
  const list = names.join("\n");
  useEffect(() => {
    if (!list) return;
    let alive = true;
    const load = () => {
      const all = list.split("\n").map(async (name) => {
        const values = await invoke<Variables>("theme_variables", { name }).catch(() => ({}));
        return [name, values] as const;
      });
      void Promise.all(all).then((entries) => alive && setVariables(Object.fromEntries(entries)));
    };
    load();
    const unlisten = listen("ui-settings", load);
    return () => {
      alive = false;
      void unlisten.then((off) => off());
    };
  }, [list]);
  return variables;
}
