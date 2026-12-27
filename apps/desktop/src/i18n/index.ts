/** 界面语言。默认跟随系统，用户的选择保存在本地。 */

import { create } from "zustand";
import { persist } from "zustand/middleware";

import { en, type Messages } from "./en";
import { zh } from "./zh";

export type Language = "en" | "zh";

const messages: Record<Language, Messages> = { en, zh };

interface LanguageState {
  language: Language;
  setLanguage: (language: Language) => void;
}

export const useLanguage = create<LanguageState>()(
  persist(
    (set) => ({
      language: navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en",
      setLanguage: (language) => set({ language }),
    }),
    { name: "language" },
  ),
);

export function useMessages(): Messages {
  return messages[useLanguage((state) => state.language)];
}

/** 填充文案中的 `{detail}` 占位符。 */
export function fill(template: string, detail: string | number): string {
  return template.replace("{detail}", String(detail));
}
