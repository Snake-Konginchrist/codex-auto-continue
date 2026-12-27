import { useEffect } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../api";

/** 托盘菜单由桌面壳创建，切换语言后把对应的文案交给它。 */
export function useTrayLabels() {
  const { t } = useTranslation();
  useEffect(() => {
    const labels = { open: t("tray.open"), quit: t("tray.quit") };
    void loadBackend()
      .then((backend) => backend.setTrayLabels(labels))
      // 失败时托盘保留英文，不影响使用，因此不打扰用户。
      .catch((error: unknown) => console.warn("cannot translate the tray menu", error));
  }, [t]);
}
