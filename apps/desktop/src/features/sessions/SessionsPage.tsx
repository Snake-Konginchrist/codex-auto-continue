import { Button, cn, Input } from "@cac/ui";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { useService } from "../../stores/service";
import {
  buildRows,
  type Filter,
  groupByProject,
  matchesFilter,
  matchesSearch,
  type SessionRow,
} from "./model";
import { SessionItem } from "./SessionItem";

const FILTERS: Filter[] = ["interrupted", "watching", "all"];

export function SessionsPage() {
  const { t } = useTranslation();
  const sessions = useService((state) => state.sessions);
  const tasks = useService((state) => state.tasks);
  const [filter, setFilter] = useState<Filter>("interrupted");
  const [query, setQuery] = useState("");

  const rows = useMemo(() => buildRows(sessions, tasks), [sessions, tasks]);
  const visible = rows.filter((row) => matchesFilter(row, filter) && matchesSearch(row, query));
  const empty = {
    interrupted: t("sessions.emptyInterrupted"),
    watching: t("sessions.emptyWatching"),
    all: t("sessions.emptyAll"),
  }[filter];

  return (
    <>
      <header className="flex flex-wrap items-center gap-3 border-b border-border px-5 py-3">
        <div role="tablist" className="flex gap-1">
          {FILTERS.map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={filter === id}
              onClick={() => setFilter(id)}
              className={cn(
                "h-8 rounded-md px-2.5 whitespace-nowrap outline-none focus-visible:ring-2 focus-visible:ring-ring",
                filter === id ? "bg-muted font-medium" : "text-muted-foreground hover:bg-muted/60",
              )}
            >
              {t(`filters.${id}`)}
              <span className="ml-1.5 text-muted-foreground tabular-nums">
                {rows.filter((row) => matchesFilter(row, id)).length}
              </span>
            </button>
          ))}
        </div>
        <Input
          type="search"
          className="ml-auto w-auto max-w-56 min-w-28 flex-1"
          placeholder={t("sessions.search")}
          aria-label={t("sessions.search")}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        {filter === "interrupted" && <WatchAllButton rows={visible} />}
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
        {visible.length === 0 && <p className="py-16 text-center text-muted-foreground">{empty}</p>}
        {groupByProject(visible).map(([project, group]) => (
          // 会话可能有几百个，不在屏幕内的分组由浏览器跳过绘制。
          <section
            key={project}
            className="mb-5 [contain-intrinsic-size:auto_300px] [content-visibility:auto]"
          >
            <h2 className="mb-1.5 text-xs font-medium text-muted-foreground">{project}</h2>
            <ul className="divide-y divide-border rounded-lg border border-border bg-card">
              {group.map((row) => (
                <SessionItem key={row.id} row={row} />
              ))}
            </ul>
          </section>
        ))}
      </div>
    </>
  );
}

function WatchAllButton({ rows }: { rows: SessionRow[] }) {
  const { t } = useTranslation();
  const act = useService((state) => state.act);
  const unwatched = rows.filter((row) => row.task === null);
  const watchAll = async () => {
    for (const row of unwatched) {
      await act({ method: "watch", params: { session_id: row.id } });
    }
  };
  return (
    <Button variant="outline" disabled={unwatched.length === 0} onClick={() => void watchAll()}>
      {t("sessions.watchAll")}
    </Button>
  );
}
