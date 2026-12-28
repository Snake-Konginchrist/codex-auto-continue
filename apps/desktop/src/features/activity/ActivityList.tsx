import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import { useService } from "../../stores/service";
import { describeEvent } from "./describe";
import { StatsBar } from "./StatsBar";

export function ActivityList() {
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  const events = useService((state) => state.events);
  const sessions = useService((state) => state.sessions);
  const tasks = useService((state) => state.tasks);

  const titles = useMemo(
    () =>
      new Map([
        ...tasks.map((task) => [task.session_id, task.title] as const),
        ...sessions.map(({ summary }) => [summary.id, summary.title] as const),
      ]),
    [sessions, tasks],
  );
  const format = useMemo(
    () => new Intl.DateTimeFormat(language, { dateStyle: "short", timeStyle: "medium" }),
    [language],
  );

  if (events.length === 0) {
    return <p className="m-auto text-muted-foreground">{t("events.empty")}</p>;
  }
  return (
    <>
      <StatsBar />
      <ol className="min-h-0 flex-1 divide-y divide-border overflow-y-auto px-5 py-2">
        {events.map((event, index) => (
          <li key={`${event.created_at}-${index}`} className="flex gap-4 py-2">
            <time className="w-36 shrink-0 text-muted-foreground tabular-nums">
              {format.format(new Date(event.created_at))}
            </time>
            <div className="min-w-0 select-text">
              <p className="break-words">{describeEvent(event.kind, t)}</p>
              <p className="truncate text-xs text-muted-foreground">
                {titles.get(event.session_id) ?? event.session_id}
              </p>
            </div>
          </li>
        ))}
      </ol>
    </>
  );
}
