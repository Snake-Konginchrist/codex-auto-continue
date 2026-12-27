import { isTauri } from "@tauri-apps/api/core";

import type { Backend } from "./backend";
import { tauriBackend } from "./tauri";

/**
 * 选择后端实现。开发时若在普通浏览器中打开，则使用演示数据，
 * 无需启动桌面壳即可调整界面；生产构建不包含演示数据。
 */
export async function loadBackend(): Promise<Backend> {
  if (import.meta.env.DEV && !isTauri()) {
    return (await import("./demo")).demoBackend;
  }
  return tauriBackend;
}
