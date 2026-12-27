/** 支持的语言，以及从系统语言到它们的对应关系。 */

/** 以 BCP 47 标签标识，名称使用该语言自身的写法，便于使用者认出。 */
export const LANGUAGES = [
  { id: "en", name: "English" },
  { id: "zh-CN", name: "简体中文" },
  { id: "zh-TW", name: "繁體中文" },
  { id: "ja", name: "日本語" },
  { id: "ko", name: "한국어" },
  { id: "de", name: "Deutsch" },
  { id: "fr", name: "Français" },
  { id: "es", name: "Español" },
] as const;

export type Language = (typeof LANGUAGES)[number]["id"];

/**
 * 去掉系统语言中的地区，例如 `fr-CA` 对应 `fr`；中文则需要区分简体与繁体。
 *
 * 不支持的语言只返回主标签，由 i18next 继续尝试用户的下一个首选语言。
 */
export function toBaseLanguage(tag: string): string {
  const [language = "", ...rest] = tag.toLowerCase().split(/[-_]/);
  if (language !== "zh") return language;
  if (rest.includes("hans")) return "zh-CN";
  return rest.some((part) => ["hant", "tw", "hk", "mo"].includes(part)) ? "zh-TW" : "zh-CN";
}
