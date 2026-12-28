/** 桌面壳提供的能力。界面只依赖本接口，不直接接触 Tauri。 */

import type { ServiceRequest } from "@cac/shared";

export interface Backend {
  /** 向后台服务发送请求。 */
  call<T>(request: ServiceRequest): Promise<T>;
  /** 启动后台服务，已在运行时没有影响。 */
  startService(): Promise<void>;
  getAutostart(): Promise<boolean>;
  setAutostart(enabled: boolean): Promise<void>;
  /** 设置托盘菜单的文案。 */
  setTrayLabels(labels: TrayLabels): Promise<void>;
  /** 显示系统通知。 */
  showNotification(title: string, body: string): Promise<void>;
  /** 在浏览器中打开链接，只允许预先登记的地址。 */
  openLink(url: string): Promise<void>;
  getAppVersion(): Promise<string>;
  /** 查询新版本，没有时返回空。 */
  checkUpdate(): Promise<string | null>;
  /** 安装最近一次查到的更新，成功后应用会重新启动。 */
  installUpdate(): Promise<void>;
}

interface TrayLabels {
  open: string;
  quit: string;
}

/** 桌面壳返回的错误。 */
export interface BackendError {
  kind: "not_running" | "failed";
  message: string;
}

export function toBackendError(error: unknown): BackendError {
  if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
    return {
      kind: error.kind === "not_running" ? "not_running" : "failed",
      message: String(error.message),
    };
  }
  return { kind: "failed", message: String(error) };
}
