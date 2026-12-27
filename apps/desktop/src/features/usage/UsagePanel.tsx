import { countdown, type UsageSnapshot, type UsageWindow, windowName } from "@cac/shared";
import { cn } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { useNow } from "../../stores/clock";

/** 侧栏顶部的额度概况。最醒目的是用户最关心的问题：还要等多久。 */
export function UsagePanel({ usage }: { usage: UsageSnapshot | null }) {
  const { t } = useTranslation();
  const now = useNow();
  if (!usage || usage.windows.length === 0) {
    return <p className="px-2.5 text-muted-foreground">{t("usage.unknown")}</p>;
  }
  const verdict = usage.allowed === false ? t("usage.exhausted") : t("usage.allowed");
  return (
    <section className="space-y-4 px-2.5">
      <header className="flex items-baseline justify-between">
        <h2 className="text-muted-foreground">{t("usage.title")}</h2>
        {usage.allowed !== null && (
          <span className={cn("font-medium", usage.allowed ? "text-primary" : "text-waiting")}>
            {verdict}
          </span>
        )}
      </header>
      {usage.windows.map((window, index) => (
        <WindowMeter key={index} window={window} now={now} />
      ))}
    </section>
  );
}

function WindowMeter({ window, now }: { window: UsageWindow; now: number }) {
  const { t } = useTranslation();
  const used = Math.min(100, Math.max(0, window.used_percent));
  const exhausted = used >= 100;
  const name = windowName(window.duration_minutes);
  return (
    <div className="space-y-1.5">
      <div className="flex items-baseline justify-between tabular-nums">
        <span className="font-medium">{name}</span>
        <span className={cn(exhausted ? "text-waiting" : "text-muted-foreground")}>{used}%</span>
      </div>
      <div
        role="meter"
        aria-label={name}
        aria-valuenow={used}
        aria-valuemin={0}
        aria-valuemax={100}
        className="h-1.5 overflow-hidden rounded-full bg-muted"
      >
        <div
          className={cn("h-full rounded-full", exhausted ? "bg-waiting" : "bg-primary")}
          style={{ width: `${used}%` }}
        />
      </div>
      {window.resets_at && (
        <p className="flex justify-between text-xs text-muted-foreground tabular-nums">
          <span>{t("usage.resetsIn")}</span>
          <span>{countdown(window.resets_at, now)}</span>
        </p>
      )}
    </div>
  );
}
