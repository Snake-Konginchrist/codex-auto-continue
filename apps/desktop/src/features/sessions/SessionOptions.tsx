import type { Task } from "@cac/shared";
import { Select } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { useService } from "../../stores/service";
import { TextField } from "../settings/fields";

const LEVELS = [
  { id: "high", value: 10 },
  { id: "normal", value: 0 },
  { id: "low", value: -10 },
] as const;

/** 单个会话的选项。命令行可以设置任意优先级，因此也要能显示不在预设中的数值。 */
export function SessionOptions({ task }: { task: Task }) {
  const { t } = useTranslation();
  const act = useService((state) => state.act);
  const fallback = useService((state) => state.settings?.resume_message ?? "");
  const configure = (patch: { message?: string; priority?: number }) =>
    void act({ method: "configure", params: { session_id: task.session_id, patch } });
  const priorityId = `priority-${task.session_id}`;
  const messageId = `message-${task.session_id}`;
  return (
    <div className="flex w-full flex-wrap items-center gap-x-6 gap-y-2 pb-1 text-xs">
      <div className="flex items-center gap-2">
        <label htmlFor={priorityId}>{t("sessions.priority")}</label>
        <Select
          id={priorityId}
          value={task.priority}
          onChange={(event) => configure({ priority: Number(event.target.value) })}
        >
          {LEVELS.map(({ id, value }) => (
            <option key={id} value={value}>
              {t(`sessions.priorities.${id}`)}
            </option>
          ))}
          {!LEVELS.some(({ value }) => value === task.priority) && (
            <option value={task.priority}>{task.priority}</option>
          )}
        </Select>
      </div>
      <div className="flex min-w-0 flex-1 items-center gap-2">
        <label htmlFor={messageId} className="whitespace-nowrap">
          {t("settings.message")}
        </label>
        <TextField
          id={messageId}
          placeholder={fallback}
          value={task.message ?? ""}
          onCommit={(message) => configure({ message })}
        />
      </div>
    </div>
  );
}
