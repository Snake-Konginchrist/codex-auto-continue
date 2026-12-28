import { Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { TextField } from "./fields";
import type { SectionProps } from "./section-props";

/** 首次开启时使用的时间段：夜间恢复，白天的额度留给自己。 */
const DEFAULT_HOURS = "22:00-08:00";

export function ActiveHoursRow({ settings, save }: SectionProps) {
  const { t } = useTranslation();
  const hours = settings.active_hours;
  const [start = "", end = ""] = hours?.split("-") ?? [];
  // 清空输入框或两端相同都不是有效的时间段，忽略后会还原为当前值。
  const commit = (from: string, to: string) => {
    if (from && to && from !== to) void save({ active_hours: `${from}-${to}` });
  };
  return (
    <SettingRow
      id="active-hours"
      label={t("settings.activeHours")}
      hint={t("settings.activeHoursHint")}
    >
      <div className="flex shrink-0 items-center gap-2">
        {hours && (
          <>
            <TextField
              id="active-from"
              type="time"
              className="w-auto"
              label={t("settings.activeFrom")}
              value={start}
              onCommit={(value) => commit(value, end)}
            />
            <span aria-hidden>–</span>
            <TextField
              id="active-to"
              type="time"
              className="w-auto"
              label={t("settings.activeTo")}
              value={end}
              onCommit={(value) => commit(start, value)}
            />
          </>
        )}
        <Switch
          id="active-hours"
          checked={hours !== null}
          onCheckedChange={(limited) => void save({ active_hours: limited ? DEFAULT_HOURS : null })}
        />
      </div>
    </SettingRow>
  );
}
