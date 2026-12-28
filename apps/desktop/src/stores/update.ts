/** 应用自身的更新状态。更新只在用户确认后安装，因为需要重新启动应用。 */

import { create } from "zustand";

import { loadBackend } from "../api";
import { toBackendError } from "../api/backend";

/** `failed` 只表示检查失败，此前发现的更新仍然可以安装。 */
type UpdatePhase = "idle" | "checking" | "latest" | "failed" | "installing";

interface UpdateState {
  phase: UpdatePhase;
  /** 可以安装的新版本。 */
  available: string | null;
  /** 已经通知过的版本。 */
  notified: string | null;
  error: string | null;
  check: () => Promise<void>;
  install: () => Promise<void>;
}

export const useUpdate = create<UpdateState>()((set, get) => ({
  phase: "idle",
  available: null,
  notified: null,
  error: null,

  check: async () => {
    // 正在检查或安装时忽略新的请求，避免替换掉正在使用的更新。
    if (get().phase === "checking" || get().phase === "installing") return;
    set({ phase: "checking", error: null });
    const backend = await loadBackend();
    try {
      const available = await backend.checkUpdate();
      set({ available, phase: available ? "idle" : "latest" });
    } catch (error) {
      set({ phase: "failed", error: toBackendError(error).message });
    }
  },

  install: async () => {
    if (get().phase === "installing") return;
    set({ phase: "installing", error: null });
    const backend = await loadBackend();
    try {
      // 成功后应用会重新启动，不会执行到后面。
      await backend.installUpdate();
    } catch (error) {
      set({ phase: "failed", error: toBackendError(error).message });
    }
  },
}));
