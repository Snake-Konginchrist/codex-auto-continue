/** 以英文文案为准检查翻译键，拼写错误会在编译时报错。 */

import "i18next";

import type en from "./locales/en.json";

declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: "translation";
    resources: { translation: typeof en };
  }
}
