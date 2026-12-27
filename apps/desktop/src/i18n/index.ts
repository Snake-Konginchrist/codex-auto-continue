/**
 * 界面语言，基于 i18next。
 *
 * 每种语言对应 `locales` 中的一个 JSON 文件。首次打开时跟随系统，
 * 用户的选择由语言检测插件保存在本地。
 */

import i18next, { type Resource } from "i18next";
import LanguageDetector from "i18next-browser-languagedetector";
import { initReactI18next } from "react-i18next";

import { type Language, LANGUAGES, toBaseLanguage } from "./languages";
import de from "./locales/de.json";
import en from "./locales/en.json";
import es from "./locales/es.json";
import fr from "./locales/fr.json";
import ja from "./locales/ja.json";
import ko from "./locales/ko.json";
import zhCN from "./locales/zh-CN.json";
import zhTW from "./locales/zh-TW.json";

/** 翻译全部随程序打包：总量很小，并且桌面应用需要离线可用。 */
export const resources = {
  en: { translation: en },
  "zh-CN": { translation: zhCN },
  "zh-TW": { translation: zhTW },
  ja: { translation: ja },
  ko: { translation: ko },
  de: { translation: de },
  fr: { translation: fr },
  es: { translation: es },
} satisfies Record<Language, Resource[string]>;

/** 初始化是同步的，因此首次渲染就能显示正确的语言。 */
export function setupI18n() {
  i18next.on("languageChanged", (language) => {
    document.documentElement.lang = language;
  });
  void i18next
    .use(LanguageDetector)
    .use(initReactI18next)
    .init({
      resources,
      supportedLngs: LANGUAGES.map(({ id }) => id),
      fallbackLng: "en",
      load: "currentOnly",
      initAsync: false,
      detection: {
        order: ["localStorage", "navigator"],
        caches: ["localStorage"],
        convertDetectedLanguage: (tag) => toBaseLanguage(tag),
      },
      // React 已经会转义文本，重复转义会使引号等字符显示错误。
      interpolation: { escapeValue: false },
    });
}
