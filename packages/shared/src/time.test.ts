import { describe, expect, it } from "vitest";

import { countdown, windowName } from "./time";

describe("countdown", () => {
  const now = Date.parse("2027-01-01T00:00:00Z");
  const after = (seconds: number) => new Date(now + seconds * 1000).toISOString();

  it("按长短选择格式", () => {
    expect(countdown(after(-5), now)).toBe("0:00");
    expect(countdown(after(245), now)).toBe("4:05");
    expect(countdown(after(3723), now)).toBe("1:02:03");
    expect(countdown(after(4 * 86_400 + 20 * 3600), now)).toBe("4d 20h");
  });
});

describe("windowName", () => {
  it("适应任意窗口长度", () => {
    expect([300, 10_080, 90, null].map(windowName)).toEqual(["5h", "7d", "90m", "–"]);
  });
});
