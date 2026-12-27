import { Button } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { useService } from "../stores/service";

/** 尚未连接到后台服务时的说明。 */
export function ServiceNotice() {
  const { t } = useTranslation();
  const error = useService((state) => state.connectionError);
  const start = useService((state) => state.start);
  if (!error) {
    return <p className="m-auto text-muted-foreground">{t("service.connecting")}</p>;
  }
  return (
    <div className="m-auto max-w-sm space-y-3 text-center">
      <h1 className="text-base font-semibold">{t("service.stopped")}</h1>
      <p className="text-muted-foreground">{t("service.stoppedHint")}</p>
      {error.kind === "failed" && (
        <p className="break-words text-destructive select-text">{error.message}</p>
      )}
      <Button onClick={() => void start()}>{t("service.start")}</Button>
    </div>
  );
}
