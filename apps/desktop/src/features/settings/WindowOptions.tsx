import { Select } from "@cac/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { useService } from "../../stores/service";
import { projectName } from "../sessions/model";
import { TextField } from "./fields";
import { HoursRow } from "./HoursRow";
import type { SectionProps } from "./section-props";
import { useModels } from "./use-models";

/** 首次限制时使用的时间段：只在白天保持，夜间不发送。 */
const DAYTIME = "08:00-22:00";

/** 保持额度窗口的各个选项，只在功能开启时显示。 */
export function WindowOptions({ settings, save }: SectionProps) {
  const { t } = useTranslation();
  const sessions = useService((state) => state.sessions);
  const models = useModels();
  const { keep_windows_session: session, keep_windows_model: model } = settings;
  const sessionOptions = useMemo(
    () =>
      sessions.map(({ summary }) => (
        <option key={summary.id} value={summary.id}>
          {`${projectName(summary.cwd)} — ${summary.title}`}
        </option>
      )),
    [sessions],
  );
  // 选择的会话可能已被删除，模型可能因切换账号而不可用，仍需显示当前的选择。
  const sessionMissing =
    session !== null && !sessions.some(({ summary }) => summary.id === session);
  const modelMissing = model !== null && !models.some(({ id }) => id === model);
  return (
    <>
      <HoursRow
        id="keep-hours"
        label={t("settings.keepHours")}
        hint={t("settings.keepHoursHint")}
        hours={settings.keep_windows_hours}
        initial={DAYTIME}
        onChange={(keep_windows_hours) => void save({ keep_windows_hours })}
      />
      <SettingRow
        id="keep-session"
        label={t("settings.keepSession")}
        hint={t("settings.keepSessionHint")}
      >
        <Select
          id="keep-session"
          className="w-64 shrink-0"
          value={session ?? ""}
          onChange={(event) => void save({ keep_windows_session: event.target.value || null })}
        >
          <option value="">{t("settings.keepSessionTemporary")}</option>
          {sessionMissing && <option value={session}>{session}</option>}
          {sessionOptions}
        </Select>
      </SettingRow>
      <SettingRow
        id="keep-model"
        label={t("settings.keepModel")}
        hint={t("settings.keepModelHint")}
      >
        <Select
          id="keep-model"
          className="w-64 shrink-0"
          value={model ?? ""}
          onChange={(event) => void save({ keep_windows_model: event.target.value || null })}
        >
          <option value="">{t("settings.keepModelDefault")}</option>
          {modelMissing && <option value={model}>{model}</option>}
          {models.map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </Select>
      </SettingRow>
      <SettingRow
        id="keep-message"
        label={t("settings.keepMessage")}
        hint={t("settings.keepMessageHint")}
      >
        <TextField
          id="keep-message"
          value={settings.keep_windows_message}
          onCommit={(keep_windows_message) => void save({ keep_windows_message })}
        />
      </SettingRow>
    </>
  );
}
