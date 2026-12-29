import { Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { TextField } from "./fields";

interface HoursRowProps {
  id: string;
  label: string;
  hint: string;
  /** 例如 `22:00-08:00`；为空表示不限制。 */
  hours: string | null;
  /** 首次开启时使用的时间段。 */
  initial: string;
  onChange: (hours: string | null) => void;
}

/** 一天中的时间段，可以整体关闭。 */
export function HoursRow({ id, label, hint, hours, initial, onChange }: HoursRowProps) {
  const { t } = useTranslation();
  const [start = "", end = ""] = hours?.split("-") ?? [];
  // 清空输入框或两端相同都不是有效的时间段，忽略后会还原为当前值。
  const commit = (from: string, to: string) => {
    if (from && to && from !== to) onChange(`${from}-${to}`);
  };
  return (
    <SettingRow id={id} label={label} hint={hint}>
      <div className="flex shrink-0 items-center gap-2">
        {hours && (
          <>
            <TextField
              id={`${id}-from`}
              type="time"
              className="w-auto"
              label={t("settings.activeFrom")}
              value={start}
              onCommit={(value) => commit(value, end)}
            />
            <span aria-hidden>–</span>
            <TextField
              id={`${id}-to`}
              type="time"
              className="w-auto"
              label={t("settings.activeTo")}
              value={end}
              onCommit={(value) => commit(start, value)}
            />
          </>
        )}
        <Switch
          id={id}
          checked={hours !== null}
          onCheckedChange={(limited) => onChange(limited ? initial : null)}
        />
      </div>
    </SettingRow>
  );
}
