import { createI18n } from "vue-i18n";
import en from "./locales/en.json";
import type { Locale } from "./types";

const messages = {
  en,
};

export type { Locale };

export const defaultLocale: Locale = "en";

export const i18n = createI18n({
  legacy: false,
  locale: defaultLocale,
  fallbackLocale: defaultLocale,
  messages,
});

export default i18n;

