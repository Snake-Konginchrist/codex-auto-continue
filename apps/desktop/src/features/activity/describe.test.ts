import { createInstance } from "i18next";
import { beforeAll, describe, expect, it } from "vitest";

import { resources } from "../../i18n";
import { describeEvent } from "./describe";

describe("describeEvent", () => {
  const i18n = createInstance();
  beforeAll(() => i18n.init({ resources }));

  it("明确区分原生目标恢复与普通消息续跑", () => {
    const t = i18n.getFixedT("en");
    const event = { type: "resume_requested", channel: "owned" } as const;
    expect(describeEvent({ ...event, native_goal: true }, t)).toContain("goal");
    expect(describeEvent({ ...event, native_goal: false }, t)).toContain("Message");
  });

  it("填入具体原因", () => {
    const t = i18n.getFixedT("zh-CN");
    const text = describeEvent({ type: "interrupted", category: "quota_exhausted" }, t);
    expect(text).toBe("中断：额度用完");
  });
});
