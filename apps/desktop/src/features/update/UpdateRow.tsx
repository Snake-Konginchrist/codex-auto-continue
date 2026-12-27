import { Button } from "@cac/ui";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../../api";
import { SettingRow } from "../../components/SettingRow";
import { useUpdate } from "../../stores/update";

/** 设置页中的当前版本与手动检查。 */
export function UpdateRow() {
  const { t } = useTranslation();
  const { phase, available, error, check } = useUpdate();
  const [version, setVersion] = useState("");

  useEffect(() => {
    void loadBackend()
      .then((backend) => backend.getAppVersion())
      .then(setVersion);
  }, []);

  const result = () => {
    if (error) return t("update.failed", { error });
    if (available) return t("update.available", { version: available });
    if (phase === "latest") return t("update.latest");
    return t("update.checkHint");
  };
  const busy = phase === "checking" || phase === "installing";

  return (
    <SettingRow label={t("update.current", { version })} hint={result()}>
      <Button variant="outline" disabled={busy} onClick={() => void check()}>
        {phase === "checking" ? t("update.checking") : t("update.check")}
      </Button>
    </SettingRow>
  );
}
