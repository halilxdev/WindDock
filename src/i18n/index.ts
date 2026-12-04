import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./en.json";
import fr from "./fr.json";

/** Language of Windows when it is French, English otherwise. */
export function windowsLanguage(): "fr" | "en" {
  return navigator.language.toLowerCase().startsWith("fr") ? "fr" : "en";
}

const language = windowsLanguage();

void i18n.use(initReactI18next).init({
  resources: { fr: { translation: fr }, en: { translation: en } },
  lng: language,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

// The page declares its language (screen readers, hyphenation, date pickers).
document.documentElement.lang = language;

export default i18n;
