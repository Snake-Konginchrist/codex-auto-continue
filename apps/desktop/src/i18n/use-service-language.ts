import { useEffect } from "react";
import { useTranslation } from "react-i18next";

import { useService } from "../stores/service";

/** 通知由后台服务发出，因此需要把界面语言告诉它。 */
export function useServiceLanguage() {
  const { language } = useTranslation().i18n;
  const known = useService((state) => state.settings?.language);
  const save = useService((state) => state.saveSettings);
  useEffect(() => {
    if (known !== undefined && known !== language) void save({ language });
  }, [known, language, save]);
}
