import { createInstance } from "i18next";
import { describe, expect, it } from "vitest";

import { resources } from ".";
import { LANGUAGES, toBaseLanguage } from "./languages";

type Tree = { [key: string]: string | Tree };

/** 展开为 `events.running` 形式的键。 */
function flatten(tree: Tree, prefix = ""): Map<string, string> {
  return new Map(
    Object.entries(tree).flatMap(([key, value]) =>
      typeof value === "string"
        ? [[prefix + key, value] as const]
        : [...flatten(value, `${prefix}${key}.`)],
    ),
  );
}

const PLURAL = /_(zero|one|two|few|many|other)$/;
const placeholders = (text: string) => (text.match(/{{\w+}}/g) ?? []).sort();
const english = flatten(resources.en.translation);

describe.each(LANGUAGES.map(({ id }) => id))("%s", (language) => {
  const texts = flatten(resources[language].translation);

  it("没有遗漏或多余的文案", () => {
    // 各语言的复数形式数量不同，以 Intl 给出的规则为准。
    const forms = new Intl.PluralRules(language).resolvedOptions().pluralCategories;
    const expected = new Set(
      [...english.keys()].flatMap((key) =>
        PLURAL.test(key) ? forms.map((form) => key.replace(PLURAL, `_${form}`)) : [key],
      ),
    );
    expect([...texts.keys()].sort()).toEqual([...expected].sort());
  });

  it("没有空白文案，占位符与英文一致", () => {
    for (const [key, text] of texts) {
      const source = english.get(key) ?? english.get(key.replace(PLURAL, "_other")) ?? "";
      expect(text.trim(), key).not.toBe("");
      expect(placeholders(text), key).toEqual(placeholders(source));
    }
  });
});

describe("语言检测", () => {
  it("归并地区，并区分简体与繁体", () => {
    const tags = ["en-GB", "fr-CA", "zh", "zh-Hans-HK", "zh-Hant", "zh-HK", "zh_TW"];
    expect(tags.map(toBaseLanguage)).toEqual([
      "en",
      "fr",
      "zh-CN",
      "zh-CN",
      "zh-TW",
      "zh-TW",
      "zh-TW",
    ]);
  });
});

describe("复数", () => {
  it("按数量选择形式", async () => {
    const i18n = createInstance();
    await i18n.init({ lng: "en", resources });
    expect(i18n.t("events.gave_up", { count: 1 })).toContain("1 attempt");
    expect(i18n.t("events.gave_up", { count: 8 })).toContain("8 attempts");
  });
});
