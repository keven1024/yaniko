import i18n from "i18next";
import mapValues from "lodash/mapValues";
import { initReactI18next } from "react-i18next";
import en from "./locales/en";
import zh from "./locales/zh";

export const languages = {
  en: { name: "English", translation: en },
  zh: { name: "简体中文", translation: zh },
};

function updateDocumentMeta() {
  document.documentElement.lang = i18n.resolvedLanguage ?? "en";
  document.title = i18n.t("meta.title");

  const setMeta = (selector: string, content: string) => {
    const element = document.querySelector<HTMLMetaElement>(selector);
    if (element) element.content = content;
  };

  setMeta('meta[name="description"]', i18n.t("meta.description"));
  setMeta('meta[property="og:title"]', i18n.t("meta.ogTitle"));
  setMeta('meta[property="og:description"]', i18n.t("meta.ogDescription"));
}

i18n.on("languageChanged", updateDocumentMeta);
i18n.on("initialized", updateDocumentMeta);

void i18n.use(initReactI18next).init({
  resources: mapValues(languages, ({ translation }) => ({ translation })),
  supportedLngs: Object.keys(languages),
  lng: localStorage.getItem("yaniko.language") || navigator.language,
  load: "languageOnly",
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});
