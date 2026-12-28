import { useEffect } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../../api";
import { useUpdate } from "../../stores/update";

/** 发现新版本时发出系统通知：窗口可能隐藏在托盘中，用户看不到横幅。每个版本只提醒一次。 */
export function useUpdateNotice() {
  const { t } = useTranslation();
  const available = useUpdate((state) => state.available);
  const notified = useUpdate((state) => state.notified);
  useEffect(() => {
    if (!available || available === notified) return;
    useUpdate.setState({ notified: available });
    const title = t("update.available", { version: available });
    void loadBackend()
      .then((backend) => backend.showNotification(title, t("update.openToInstall")))
      // 横幅仍会显示，因此不需要再提示用户。
      .catch((error: unknown) => console.warn("cannot show a notification", error));
  }, [available, notified, t]);
}
