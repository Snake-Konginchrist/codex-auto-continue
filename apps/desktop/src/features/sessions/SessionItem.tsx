import { countdown, type Task, type TaskState } from "@cac/shared";
import { Badge, type BadgeTone, Button } from "@cac/ui";
import { Eye, Pause, Play, StepForward, X } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { useNow } from "../../stores/clock";
import { useService } from "../../stores/service";
import type { SessionRow } from "./model";

const STATE_TONE: Record<TaskState, BadgeTone> = {
  watching: "neutral",
  waiting_quota: "waiting",
  waiting_retry: "waiting",
  resuming: "active",
  running: "active",
  paused: "neutral",
  needs_attention: "problem",
};

export function SessionItem({ row }: { row: SessionRow }) {
  const { t } = useTranslation();
  const { task } = row;
  return (
    <li className="flex items-center gap-3 py-2 pr-2 pl-3.5">
      <div className="min-w-0 flex-1">
        <p className="truncate" title={row.title}>
          {row.title}
        </p>
        <p className="flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground">
          {row.failure && <span>{t(`failure.${row.failure}`)}</span>}
          {row.goal && <span>{t(`goal.${row.goal}`)}</span>}
          {task && <NextCheck task={task} />}
          {task?.last_error && (
            <span className="text-destructive select-text">{task.last_error}</span>
          )}
        </p>
      </div>
      {task && <Badge tone={STATE_TONE[task.state]}>{t(`state.${task.state}`)}</Badge>}
      <SessionActions row={row} />
    </li>
  );
}

function NextCheck({ task }: { task: Task }) {
  const { t } = useTranslation();
  const now = useNow();
  if (!task.next_check_at) return null;
  return (
    <span className="tabular-nums">
      {Date.parse(task.next_check_at) <= now
        ? t("sessions.checking")
        : t("sessions.nextCheck", { time: countdown(task.next_check_at, now) })}
    </span>
  );
}

function SessionActions({ row }: { row: SessionRow }) {
  const { t } = useTranslation();
  const act = useService((state) => state.act);
  const run = (method: "watch" | "unwatch" | "pause" | "unpause" | "recover") => () =>
    void act({ method, params: { session_id: row.id } });

  const state = row.task?.state;
  if (!state) {
    return (
      <Button variant="outline" onClick={run("watch")}>
        <Eye />
        {t("sessions.watch")}
      </Button>
    );
  }
  const stopped = state === "paused" || state === "needs_attention";
  const inFlight = state === "resuming" || state === "running";
  return (
    <div className="flex">
      {row.failure && !inFlight && (
        <IconAction label={t("sessions.recover")} onClick={run("recover")}>
          <StepForward />
        </IconAction>
      )}
      {stopped ? (
        <IconAction label={t("sessions.unpause")} onClick={run("unpause")}>
          <Play />
        </IconAction>
      ) : (
        <IconAction label={t("sessions.pause")} onClick={run("pause")}>
          <Pause />
        </IconAction>
      )}
      <IconAction label={t("sessions.unwatch")} onClick={run("unwatch")}>
        <X />
      </IconAction>
    </div>
  );
}

interface IconActionProps {
  label: string;
  onClick: () => void;
  children: ReactNode;
}

function IconAction({ label, onClick, children }: IconActionProps) {
  return (
    <Button variant="ghost" size="icon" title={label} aria-label={label} onClick={onClick}>
      {children}
    </Button>
  );
}
