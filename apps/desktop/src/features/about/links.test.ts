import { expect, it } from "vitest";

import capability from "../../../src-tauri/capabilities/default.json";
import { LINKS } from "./links";

it("所有链接都已登记，否则在应用中无法打开", () => {
  const allowed = capability.permissions.flatMap((permission) =>
    typeof permission === "string" ? [] : permission.allow.map(({ url }) => url),
  );
  for (const { url } of LINKS) {
    const covered = allowed.some((rule) =>
      rule.endsWith("/*") ? url.startsWith(rule.slice(0, -1)) : url === rule,
    );
    expect(covered, url).toBe(true);
  }
});
