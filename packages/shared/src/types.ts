/**
 * 后台服务返回的数据结构，与 Rust 侧 `cac-domain`、`cac-ipc` 的定义保持一致。
 */

export type FailureCategory =
  | "quota_exhausted"
  | "rate_limited"
  | "network"
  | "server_error"
  | "host_terminated"
  | "spend_limit"
  | "authentication"
  | "context_window"
  | "policy_blocked"
  | "invalid_request"
  | "unknown";

export type GoalStatus =
  "active" | "paused" | "blocked" | "usage_limited" | "budget_limited" | "complete";

export type TaskState =
  | "watching"
  | "waiting_quota"
  | "waiting_retry"
  | "resuming"
  | "running"
  | "paused"
  | "needs_attention";

export type ResumeChannel = "owned" | "handed_off";

export interface UsageWindow {
  used_percent: number;
  duration_minutes: number | null;
  resets_at: string | null;
}

export interface UsageSnapshot {
  /** 服务端是否允许继续使用套餐额度；为空表示没有给出结论。 */
  allowed: boolean | null;
  windows: UsageWindow[];
  plan: string | null;
  fetched_at: string;
}

export interface ServiceStatus {
  protocol: number;
  version: string;
  enabled: boolean;
  codex_version: string | null;
  usage: UsageSnapshot | null;
  last_error: string | null;
  last_scan_at: string | null;
}

export interface SessionSummary {
  id: string;
  title: string;
  cwd: string;
  origin: string;
  updated_at: string;
}

export interface SessionOverview {
  summary: SessionSummary;
  failure: FailureCategory | null;
  goal_status: GoalStatus | null;
  watched: boolean;
}

export interface Task {
  session_id: string;
  title: string;
  cwd: string;
  origin: string;
  state: TaskState;
  failure: FailureCategory | null;
  goal_status: GoalStatus | null;
  attempts: number;
  recovered_count: number;
  next_check_at: string | null;
  message: string | null;
  priority: number;
  last_error: string | null;
  updated_at: string;
}

export type EventKind =
  | { type: "watched" | "auto_watched" | "unwatched" | "paused" | "unpaused" }
  | { type: "continued_elsewhere" | "running" | "handoff_timed_out" }
  | { type: "stopped_by_user" | "recovered" }
  | { type: "interrupted" | "not_recoverable"; category: FailureCategory }
  | { type: "gave_up"; attempts: number }
  | { type: "resume_requested"; native_goal: boolean; channel: ResumeChannel }
  | { type: "resume_failed"; error: string };

export interface TaskEvent {
  session_id: string;
  kind: EventKind;
  created_at: string;
}

export interface Settings {
  enabled: boolean;
  auto_enroll: boolean;
  auto_enroll_max_age_hours: number;
  resume_message: string;
  max_concurrent: number;
  max_attempts: number;
  poll_interval_secs: number;
  quota_poll_secs: number;
  reset_grace_secs: number;
  backoff_base_secs: number;
  backoff_max_secs: number;
  handoff_timeout_secs: number;
  discovery_limit: number;
  codex_path: string | null;
}

/** 可发送给后台服务的请求。 */
export type ServiceRequest =
  | { method: "status" | "sessions" | "tasks" | "get_settings" }
  | { method: "events"; params: { limit: number } }
  | {
      method: "watch" | "unwatch" | "pause" | "unpause" | "recover";
      params: { session_id: string };
    }
  | { method: "save_settings"; params: { settings: Settings } };
