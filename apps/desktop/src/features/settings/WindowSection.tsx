import { Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { SettingSection } from "../../components/SettingSection";
import type { SectionProps } from "./section-props";
import { WindowOptions } from "./WindowOptions";

/** 保持额度窗口：窗口从第一次使用时才开始计时，提前开始可以使重置时间提前。 */
export function WindowSection({ settings, save }: SectionProps) {
  const { t } = useTranslation();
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
      {settings.keep_windows_open && <WindowOptions settings={settings} save={save} />}
    </SettingSection>
  );
}
