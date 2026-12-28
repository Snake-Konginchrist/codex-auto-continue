import { Select, Switch } from "@cac/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { SettingSection } from "../../components/SettingSection";
import { useService } from "../../stores/service";
import { projectName } from "../sessions/model";
import type { SectionProps } from "./section-props";

/** 保持额度窗口：窗口从第一次使用时才开始计时，提前开始可以使重置时间提前。 */
export function WindowSection({ settings, save }: SectionProps) {
  const { t } = useTranslation();
  const sessions = useService((state) => state.sessions);
  const chosen = settings.keep_windows_session;
  const options = useMemo(
    () =>
      sessions.map(({ summary }) => (
        <option key={summary.id} value={summary.id}>
          {`${projectName(summary.cwd)} — ${summary.title}`}
        </option>
      )),
    [sessions],
  );
  const missing = chosen !== null && !sessions.some(({ summary }) => summary.id === chosen);
  return (
    <SettingSection title={t("settings.windows")}>
      <SettingRow
        id="keep-windows"
        label={t("settings.keepWindows")}
        hint={t("settings.keepWindowsHint")}
      >
        <Switch
          id="keep-windows"
          checked={settings.keep_windows_open}
          onCheckedChange={(keep_windows_open) => void save({ keep_windows_open })}
        />
      </SettingRow>
      {settings.keep_windows_open && (
        <SettingRow
          id="keep-session"
          label={t("settings.keepSession")}
          hint={t("settings.keepSessionHint")}
        >
          <Select
            id="keep-session"
            className="w-64"
            value={chosen ?? ""}
            onChange={(event) => void save({ keep_windows_session: event.target.value || null })}
          >
            <option value="">{t("settings.keepSessionTemporary")}</option>
            {/* 会话可能已被删除或归档，仍需显示当前的选择。 */}
            {missing && <option value={chosen}>{chosen}</option>}
            {options}
          </Select>
        </SettingRow>
      )}
    </SettingSection>
  );
}
