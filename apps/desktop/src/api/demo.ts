/** 演示数据，仅用于在浏览器中开发界面。 */

import type {
  FailureCategory,
  GoalStatus,
  ServiceRequest,
  SessionOverview,
  Settings,
  Task,
  TaskEvent,
  TaskState,
} from "@cac/shared";

import type { Backend } from "./backend";

const minutes = (value: number) => new Date(Date.now() + value * 60_000).toISOString();

function session(
  id: string,
  title: string,
  project: string,
  failure: FailureCategory | null = null,
  goal: GoalStatus | null = null,
): SessionOverview {
  const summary = { id, title, cwd: `/demo/${project}`, origin: "demo", updated_at: minutes(-9) };
  return { summary, failure, goal_status: goal, watched: false };
}

const sessions: SessionOverview[] = [
  session(
    "d1",
    "Migrate the billing module to the new API",
    "storefront",
    "quota_exhausted",
    "usage_limited",
  ),
  session("d2", "Fix flaky checkout tests", "storefront", "quota_exhausted"),
  session("d3", "Write the import guide", "docs-site", "network"),
  session("d4", "Add keyboard shortcuts to the editor", "notes-app", null, "active"),
  session("d5", "Refactor the sync engine", "notes-app", "context_window"),
  session("d6", "Review the release checklist", "docs-site"),
];

function task(index: number, state: TaskState, next: string | null = null): Task {
  const source = sessions[index] as SessionOverview;
  source.watched = true;
  const { id, title, cwd, origin, updated_at } = source.summary;
  return {
    session_id: id,
    title,
    cwd,
    origin,
    state,
    updated_at,
    failure: source.failure,
    goal_status: source.goal_status,
    attempts: 0,
    recovered_count: 0,
    next_check_at: next,
    message: null,
    priority: 0,
    last_error: null,
  };
}

let tasks = [
  task(0, "waiting_quota", minutes(42)),
  task(2, "waiting_retry", minutes(1)),
  task(3, "running"),
  task(4, "needs_attention"),
];

let settings: Settings = {
  enabled: true,
  auto_enroll: false,
  auto_enroll_max_age_hours: 168,
  resume_message: "继续",
  max_concurrent: 2,
  max_attempts: 8,
  poll_interval_secs: 30,
  quota_poll_secs: 300,
  reset_grace_secs: 30,
  backoff_base_secs: 30,
  backoff_max_secs: 1800,
  handoff_timeout_secs: 180,
  codex_path: null,
  active_hours: null,
  reserve_percent: 0,
  keep_windows_open: false,
  keep_windows_session: null,
  keep_windows_hours: null,
  keep_windows_model: null,
  keep_windows_message: "Reply with OK and nothing else.",
  keep_awake: false,
  notify_desktop: true,
  push_url: null,
  language: "en",
};

const events: TaskEvent[] = [
  { session_id: "d4", created_at: minutes(-2), kind: { type: "running" } },
  {
    session_id: "d4",
    created_at: minutes(-3),
    kind: { type: "resume_requested", native_goal: true, channel: "handed_off" },
  },
  {
    session_id: "d1",
    created_at: minutes(-9),
    kind: { type: "interrupted", category: "quota_exhausted" },
  },
  { session_id: "d1", created_at: minutes(-60), kind: { type: "recovered" } },
];

function status() {
  const window = (used_percent: number, duration_minutes: number, reset: number) => ({
    used_percent,
    duration_minutes,
    resets_at: minutes(reset),
  });
  return {
    protocol: 1,
    version: "0.3.0",
    enabled: settings.enabled,
    codex_version: "0.180.0",
    usage: {
      allowed: false,
      plan: "plus",
      fetched_at: minutes(0),
      windows: [window(100, 300, 42), window(48, 10_080, 7000)],
    },
    last_error: null,
    last_scan_at: minutes(0),
    hold: null,
  };
}

function setState(id: string, state: TaskState) {
  tasks = tasks.map((item) => (item.session_id === id ? { ...item, state } : item));
}

function respond(request: ServiceRequest): unknown {
  switch (request.method) {
    case "status":
      return status();
    case "sessions":
      return sessions.map((item) => ({
        ...item,
        watched: tasks.some((entry) => entry.session_id === item.summary.id),
      }));
    case "tasks":
      return tasks;
    case "models":
      return [
        { id: "gpt-6.3-astra", name: "GPT-6.3-Astra" },
        { id: "gpt-6-luna", name: "GPT-6-Luna" },
      ];
    case "events":
      return events;
    case "stats":
      return {
        recovered: 14,
        unresolved: 1,
        interruptions: [
          { category: "quota_exhausted", count: 12 },
          { category: "network", count: 4 },
        ],
      };
    case "test_notification":
      return null;
    case "configure": {
      const { session_id, patch } = request.params;
      tasks = tasks.map((item) => (item.session_id === session_id ? { ...item, ...patch } : item));
      return null;
    }
    case "get_settings":
      return settings;
    case "save_settings":
      settings = request.params.settings;
      return settings;
    case "watch":
    case "recover": {
      const id = request.params.session_id;
      const index = sessions.findIndex((item) => item.summary.id === id);
      tasks = [...tasks.filter((item) => item.session_id !== id), task(index, "waiting_retry")];
      return null;
    }
    case "unwatch":
      tasks = tasks.filter((item) => item.session_id !== request.params.session_id);
      return null;
    case "pause":
      setState(request.params.session_id, "paused");
      return null;
    case "unpause":
      setState(request.params.session_id, "watching");
      return null;
  }
}

export const demoBackend: Backend = {
  call: <T>(request: ServiceRequest) => Promise.resolve(respond(request) as T),
  startService: () => Promise.resolve(),
  getAutostart: () => Promise.resolve(false),
  setAutostart: () => Promise.resolve(),
  setTrayLabels: () => Promise.resolve(),
  showNotification: () => Promise.resolve(),
  openLink: () => Promise.resolve(),
  getAppVersion: () => Promise.resolve("0.3.0"),
  checkUpdate: () => Promise.resolve("0.4.0"),
  installUpdate: () => Promise.reject(new Error("not available in the demo")),
};
