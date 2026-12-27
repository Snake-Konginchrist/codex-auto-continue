import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Backend } from "../api/backend";
import { useUpdate } from "./update";

const backend = vi.hoisted(() => ({ checkUpdate: vi.fn(), installUpdate: vi.fn() }));
vi.mock("../api", () => ({ loadBackend: () => Promise.resolve(backend as unknown as Backend) }));

describe("useUpdate", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useUpdate.setState({ phase: "idle", available: null, error: null });
  });

  it("区分有新版本与已是最新", async () => {
    backend.checkUpdate.mockResolvedValueOnce("0.2.0").mockResolvedValueOnce(null);
    await useUpdate.getState().check();
    expect(useUpdate.getState()).toMatchObject({ available: "0.2.0", phase: "idle" });
    await useUpdate.getState().check();
    expect(useUpdate.getState()).toMatchObject({ available: null, phase: "latest" });
  });

  it("再次检查失败时，已发现的更新仍可安装", async () => {
    backend.checkUpdate.mockResolvedValueOnce("0.2.0").mockRejectedValueOnce("offline");
    await useUpdate.getState().check();
    await useUpdate.getState().check();
    expect(useUpdate.getState()).toMatchObject({ available: "0.2.0", error: "offline" });
  });

  it("安装期间不再检查，失败后可以重试", async () => {
    let fail: (reason: string) => void = () => undefined;
    backend.installUpdate.mockReturnValueOnce(new Promise((_, reject) => (fail = reject)));
    const installing = useUpdate.getState().install();
    await useUpdate.getState().check();
    expect(backend.checkUpdate).not.toHaveBeenCalled();
    fail("disk full");
    await installing;
    expect(useUpdate.getState()).toMatchObject({ phase: "failed", error: "disk full" });
  });
});
