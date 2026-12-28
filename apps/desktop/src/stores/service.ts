/** 后台服务状态的本地镜像。界面不做业务判断，只展示服务端给出的结果。 */

import type {
  ServiceRequest,
  ServiceStatus,
  SessionOverview,
  Settings,
  Task,
  TaskEvent,
} from "@cac/shared";
import { create } from "zustand";

import { loadBackend } from "../api";
import { type BackendError, toBackendError } from "../api/backend";

const EVENT_LIMIT = 100;

/** 内容没有变化时沿用原来的对象，避免每两秒重新渲染几百个会话。 */
function keepIfSame<T>(current: T, next: T): T {
  return JSON.stringify(current) === JSON.stringify(next) ? current : next;
}

interface ServiceState {
  status: ServiceStatus | null;
  sessions: SessionOverview[];
  tasks: Task[];
  events: TaskEvent[];
  settings: Settings | null;
  /** 无法连接后台服务的原因；连接正常时为空。 */
  connectionError: BackendError | null;
  /** 最近一次操作失败的说明，由用户手动关闭。 */
  actionError: string | null;
  refresh: () => Promise<void>;
  start: () => Promise<void>;
  /** 执行一项操作并立即刷新。 */
  act: (request: ServiceRequest) => Promise<void>;
  saveSettings: (change: Partial<Settings>) => Promise<void>;
  dismissError: () => void;
}

export const useService = create<ServiceState>()((set, get) => ({
  status: null,
  sessions: [],
  tasks: [],
  events: [],
  settings: null,
  connectionError: null,
  actionError: null,

  refresh: async () => {
    const backend = await loadBackend();
    try {
      const [status, sessions, tasks, events, settings] = await Promise.all([
        backend.call<ServiceStatus>({ method: "status" }),
        backend.call<SessionOverview[]>({ method: "sessions" }),
        backend.call<Task[]>({ method: "tasks" }),
        backend.call<TaskEvent[]>({ method: "events", params: { limit: EVENT_LIMIT } }),
        backend.call<Settings>({ method: "get_settings" }),
      ]);
      set((state) => ({
        status,
        sessions: keepIfSame(state.sessions, sessions),
        tasks: keepIfSame(state.tasks, tasks),
        events: keepIfSame(state.events, events),
        settings: keepIfSame(state.settings, settings),
        connectionError: null,
      }));
    } catch (error) {
      set({ connectionError: toBackendError(error) });
    }
  },

  start: async () => {
    const backend = await loadBackend();
    try {
      await backend.startService();
      await get().refresh();
    } catch (error) {
      set({ connectionError: toBackendError(error) });
    }
  },

  act: async (request) => {
    const backend = await loadBackend();
    try {
      await backend.call(request);
      set({ actionError: null });
    } catch (error) {
      set({ actionError: toBackendError(error).message });
    }
    await get().refresh();
  },

  saveSettings: async (change) => {
    const { settings } = get();
    if (!settings) return;
    await get().act({ method: "save_settings", params: { settings: { ...settings, ...change } } });
  },

  dismissError: () => set({ actionError: null }),
}));
