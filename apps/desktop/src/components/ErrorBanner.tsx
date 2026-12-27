import { Button } from "@cac/ui";
import { X } from "lucide-react";
import { useTranslation } from "react-i18next";

import { useService } from "../stores/service";

/** 顶部提示：优先显示操作失败，其次是 Codex 连接问题。 */
export function ErrorBanner() {
  const { t } = useTranslation();
  const actionError = useService((state) => state.actionError);
  const codexError = useService((state) => state.status?.last_error ?? null);
  const dismiss = useService((state) => state.dismissError);
  if (!actionError && !codexError) return null;
  return (
    <div
      role="alert"
      className="flex items-center gap-3 border-b border-destructive/30 bg-destructive/8 py-1.5 pr-2 pl-5"
    >
      <p className="min-w-0 flex-1 break-words text-destructive select-text">
        {actionError ?? t("service.problem", { error: codexError })}
      </p>
      {actionError && (
        <Button variant="ghost" size="icon" aria-label={t("common.dismiss")} onClick={dismiss}>
          <X />
        </Button>
      )}
    </div>
  );
}
