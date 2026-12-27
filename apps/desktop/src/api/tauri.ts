import { invoke } from "@tauri-apps/api/core";

import type { Backend } from "./backend";

export const tauriBackend: Backend = {
  call: (request) => invoke("call_service", { request }),
  startService: () => invoke("start_service"),
  getAutostart: () => invoke("get_autostart"),
  setAutostart: (enabled) => invoke("set_autostart", { enabled }),
  setTrayLabels: ({ open, quit }) => invoke("set_tray_labels", { open, quit }),
};
