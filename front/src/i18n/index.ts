import i18n from "i18next";
import { initReactI18next } from "react-i18next";

export const languages = {
  en: { name: "English" },
  zh: { name: "简体中文" },
  "zh-TW": { name: "繁體中文（台灣）" },
  "zh-HK": { name: "繁體中文（香港）" },
  ja: { name: "日本語" },
  ko: { name: "한국어" },
  fr: { name: "Français" },
  de: { name: "Deutsch" },
  es: { name: "Español" },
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

export const i18nReady = i18n
  .use({
    type: "backend",
    callbackApi: false,
    async read(language: string) {
      return (await import(`./locales/${language}/index.ts`)).default;
    },
  })
  .use(initReactI18next)
  .init({
    supportedLngs: Object.keys(languages),
    lng: localStorage.getItem("yaniko.language") || navigator.language,
    load: "all",
    fallbackLng: "en",
    interpolation: { escapeValue: false },
  });
