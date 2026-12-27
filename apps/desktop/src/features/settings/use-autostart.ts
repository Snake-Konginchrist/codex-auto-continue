import { useEffect, useState } from "react";

import { loadBackend } from "../../api";
import { toBackendError } from "../../api/backend";
import { useService } from "../../stores/service";

/** 开机自启状态。它由操作系统管理，不属于后台服务的设置。 */
export function useAutostart() {
  const [enabled, setEnabled] = useState(false);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void loadBackend()
      .then((backend) => backend.getAutostart())
      .then((value) => active && setEnabled(value))
      .catch((cause: unknown) => active && setError(toBackendError(cause).message))
      .finally(() => active && setBusy(false));
    return () => {
      active = false;
    };
  }, []);

  const change = async (next: boolean) => {
    setBusy(true);
    try {
      const backend = await loadBackend();
      await backend.setAutostart(next);
      setEnabled(next);
      setError(null);
    } catch (cause) {
      setError(toBackendError(cause).message);
    }
    setBusy(false);
    // 切换期间服务会重启，立即同步一次状态。
    await useService.getState().start();
  };

  return { enabled, busy, error, change };
}
