import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import i18n, { windowsLanguage } from "./i18n";
import type { UiSettings } from "./types";

/** Names of the custom properties set by the current theme, to clear them when it changes. */
let applied: string[] = [];

function apply(settings: UiSettings) {
  const language = settings.language === "auto" ? windowsLanguage() : settings.language;
  void i18n.changeLanguage(language);
  document.documentElement.lang = language;

  const style = document.documentElement.style;
  for (const name of applied) style.removeProperty(name);
  applied = Object.keys(settings.variables);
  for (const [name, value] of Object.entries(settings.variables)) style.setProperty(name, value);
}

/** Applies the language and the theme chosen in `config.json`, now and at every change. */
export function useUiSettings() {
  useEffect(() => {
    let active = true;
    void invoke<UiSettings>("ui_settings").then((settings) => active && apply(settings));
    const unlisten = listen<UiSettings>("ui-settings", (event) => apply(event.payload));
    return () => {
      active = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
}
