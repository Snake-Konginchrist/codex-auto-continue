import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

import type { Backend } from "./backend";

export const tauriBackend: Backend = {
  call: (request) => invoke("call_service", { request }),
  startService: () => invoke("start_service"),
  getAutostart: () => invoke("get_autostart"),
  setAutostart: (enabled) => invoke("set_autostart", { enabled }),
  setTrayLabels: ({ open, quit }) => invoke("set_tray_labels", { open, quit }),
  showNotification: (title, body) => invoke("show_notification", { title, body }),
  openLink: (url) => openUrl(url),
  getAppVersion: () => getVersion(),
  checkUpdate: async () =>
    (await invoke<{ version: string } | null>("check_update"))?.version ?? null,
  installUpdate: () => invoke("install_update"),
};
