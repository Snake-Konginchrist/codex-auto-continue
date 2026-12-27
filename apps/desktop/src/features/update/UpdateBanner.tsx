import { Button } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { useUpdate } from "../../stores/update";

/** 发现新版本时显示在页面顶部。 */
export function UpdateBanner() {
  const { t } = useTranslation();
  const { available, phase, error, install } = useUpdate();
  if (!available) return null;
  const installing = phase === "installing";
  return (
    <div
      role="status"
      className="flex items-center gap-3 border-b border-border bg-primary/8 py-1.5 pr-2 pl-5"
    >
      <div className="min-w-0 flex-1">
        <p>{t("update.available", { version: available })}</p>
        <p className="text-xs break-words text-muted-foreground">
          {error ? t("update.failed", { error }) : t("update.installHint")}
        </p>
      </div>
      <Button disabled={installing} onClick={() => void install()}>
        {installing ? t("update.installing") : t("update.install")}
      </Button>
    </div>
  );
}
