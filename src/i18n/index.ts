import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./en.json";
import fr from "./fr.json";

/** Language of the interface: Windows' language when it is French, English otherwise. */
const language = navigator.language.toLowerCase().startsWith("fr") ? "fr" : "en";

void i18n.use(initReactI18next).init({
  resources: { fr: { translation: fr }, en: { translation: en } },
  lng: language,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

// The page declares its language (screen readers, hyphenation, date pickers).
document.documentElement.lang = language;

export default i18n;
