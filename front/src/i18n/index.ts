import i18n from "i18next";
import mapValues from "lodash/mapValues";
import { initReactI18next } from "react-i18next";
import en from "./en.json";
import zh from "./zh.json";

export const languages = {
  en: { name: "English", translation: en },
  zh: { name: "简体中文", translation: zh },
};

i18n.on("languageChanged", () => {
  document.documentElement.lang = i18n.resolvedLanguage ?? "en";
});

void i18n.use(initReactI18next).init({
  resources: mapValues(languages, ({ translation }) => ({ translation })),
  supportedLngs: Object.keys(languages),
  lng: localStorage.getItem("yaniko.language") || navigator.language,
  load: "languageOnly",
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});
