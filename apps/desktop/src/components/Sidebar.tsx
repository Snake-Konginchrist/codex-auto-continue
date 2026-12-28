import { cn } from "@cac/ui";
import { Activity, Info, MessagesSquare, Settings } from "lucide-react";
import { useTranslation } from "react-i18next";

import { UsagePanel } from "../features/usage/UsagePanel";
import { useService } from "../stores/service";

export type Page = "sessions" | "activity" | "settings" | "about";

const PAGES = [
  { id: "sessions", icon: MessagesSquare },
  { id: "activity", icon: Activity },
  { id: "settings", icon: Settings },
  { id: "about", icon: Info },
] as const;

interface SidebarProps {
  page: Page;
  onNavigate: (page: Page) => void;
}

export function Sidebar({ page, onNavigate }: SidebarProps) {
  const { t } = useTranslation();
  const status = useService((state) => state.status);
  const recoveryState = !status?.enabled
    ? t("service.recoveryOff")
    : status.hold
      ? t(`hold.${status.hold}`)
      : t("service.recoveryOn");
  return (
    <aside className="flex w-60 shrink-0 flex-col gap-6 border-r border-border px-3 py-5">
      <UsagePanel usage={status?.usage ?? null} />
      <nav className="flex flex-col gap-0.5">
        {PAGES.map(({ id, icon: Icon }) => (
          <button
            key={id}
            type="button"
            aria-current={page === id ? "page" : undefined}
            onClick={() => onNavigate(id)}
            className={cn(
              "flex h-8 items-center gap-2.5 rounded-md px-2.5 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring",
              page === id ? "bg-muted font-medium" : "text-muted-foreground hover:bg-muted/60",
            )}
          >
            <Icon className="size-4" aria-hidden />
            {t(`nav.${id}`)}
          </button>
        ))}
      </nav>
      {status && (
        <div className="mt-auto space-y-1 px-2.5 text-xs text-muted-foreground">
          <p className="flex items-center gap-2">
            <span
              aria-hidden
              className={cn(
                "size-1.5 rounded-full",
                status.enabled && !status.hold ? "bg-primary" : "bg-muted-foreground/50",
              )}
            />
            {recoveryState}
          </p>
          {status.codex_version && <p>Codex {status.codex_version}</p>}
        </div>
      )}
    </aside>
  );
}
