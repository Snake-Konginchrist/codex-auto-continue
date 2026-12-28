import type { RecoveryStats } from "@cac/shared";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../../api";
import { useService } from "../../stores/service";

/** 最近 30 天的恢复统计。只在出现新的动态时重新计算。 */
export function StatsBar() {
  const { t } = useTranslation();
  const latest = useService((state) => state.events[0]?.created_at);
  const [stats, setStats] = useState<RecoveryStats | null>(null);

  useEffect(() => {
    void loadBackend()
      .then((backend) => backend.call<RecoveryStats>({ method: "stats" }))
      .then(setStats)
      // 连接问题已由其他地方提示，这里保留上一次的结果。
      .catch((error: unknown) => console.warn("cannot read the statistics", error));
  }, [latest]);

  if (!stats) return null;
  const [top] = stats.interruptions;
  const items = [
    [t("stats.recovered"), String(stats.recovered)],
    [t("stats.unresolved"), String(stats.unresolved)],
    ...(top ? [[t("stats.mostCommon"), `${t(`failure.${top.category}`)} (${top.count})`]] : []),
  ];
  return (
    <header className="flex flex-wrap items-baseline gap-x-6 gap-y-1 border-b border-border px-5 py-3">
      <h1 className="font-medium">{t("stats.period")}</h1>
      <dl className="flex flex-wrap gap-x-6 gap-y-1">
        {items.map(([label, value]) => (
          <div key={label} className="flex gap-1.5">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="font-medium tabular-nums">{value}</dd>
          </div>
        ))}
      </dl>
    </header>
  );
}
