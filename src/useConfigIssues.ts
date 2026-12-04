import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { ConfigIssue } from "./types";

/** The problems with `config.json` or the theme, kept up to date (empty when all is well). */
export function useConfigIssues(): ConfigIssue[] {
  const [issues, setIssues] = useState<ConfigIssue[]>([]);
  useEffect(() => {
    let active = true;
    void invoke<ConfigIssue[]>("config_issues").then((list) => active && setIssues(list));
    const unlisten = listen<ConfigIssue[]>("config-issues", (event) => setIssues(event.payload));
    return () => {
      active = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return issues;
}
