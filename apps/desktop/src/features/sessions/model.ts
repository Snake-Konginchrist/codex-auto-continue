/** 会话列表的数据整理：合并会话与任务、筛选、按项目分组。 */

import type { FailureCategory, GoalStatus, SessionOverview, Task } from "@cac/shared";

export type Filter = "interrupted" | "watching" | "all";

export interface SessionRow {
  id: string;
  title: string;
  project: string;
  failure: FailureCategory | null;
  goal: GoalStatus | null;
  /** 为空表示没有被监视。 */
  task: Task | null;
}

/** 以目录的最后一段作为项目名，同时兼容两种路径分隔符。 */
export function projectName(cwd: string): string {
  return (
    cwd
      .split(/[\\/]/)
      .filter((part) => part !== "")
      .at(-1) ?? "/"
  );
}

/** 合并两个来源。较旧的任务可能不在最近会话中，此时用任务自身的信息补全。 */
export function buildRows(sessions: SessionOverview[], tasks: Task[]): SessionRow[] {
  const taskById = new Map(tasks.map((task) => [task.session_id, task]));
  const recent = new Set(sessions.map(({ summary }) => summary.id));
  const rows = sessions.map(({ summary, failure, goal_status }) => ({
    id: summary.id,
    title: summary.title,
    project: projectName(summary.cwd),
    failure,
    goal: goal_status,
    task: taskById.get(summary.id) ?? null,
  }));
  const older = tasks
    .filter((task) => !recent.has(task.session_id))
    .map((task) => ({
      id: task.session_id,
      title: task.title,
      project: projectName(task.cwd),
      failure: task.failure,
      goal: task.goal_status,
      task,
    }));
  return [...rows, ...older];
}

export function matchesFilter(row: SessionRow, filter: Filter): boolean {
  switch (filter) {
    case "interrupted":
      return row.failure !== null;
    case "watching":
      return row.task !== null;
    case "all":
      return true;
  }
}

export function matchesSearch(row: SessionRow, query: string): boolean {
  const needle = query.trim().toLowerCase();
  return row.title.toLowerCase().includes(needle) || row.project.toLowerCase().includes(needle);
}

/** 按项目分组，保持首次出现的顺序，即最近活动的项目在前。 */
export function groupByProject(rows: SessionRow[]): [string, SessionRow[]][] {
  const groups = new Map<string, SessionRow[]>();
  for (const row of rows) {
    const group = groups.get(row.project);
    if (group) group.push(row);
    else groups.set(row.project, [row]);
  }
  return [...groups];
}
