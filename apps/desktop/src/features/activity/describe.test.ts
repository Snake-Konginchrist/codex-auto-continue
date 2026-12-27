import { describe, expect, it } from "vitest";

import { en } from "../../i18n/en";
import { zh } from "../../i18n/zh";
import { describeEvent } from "./describe";

describe("describeEvent", () => {
  it("明确区分原生目标恢复与普通消息续跑", () => {
    const event = { type: "resume_requested", channel: "owned" } as const;
    expect(describeEvent({ ...event, native_goal: true }, en)).toContain("goal");
    expect(describeEvent({ ...event, native_goal: false }, en)).toContain("Message");
  });

  it("填入具体原因", () => {
    const text = describeEvent({ type: "interrupted", category: "quota_exhausted" }, zh);
    expect(text).toBe("中断：额度用完");
  });
});
