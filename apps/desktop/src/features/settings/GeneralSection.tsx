import { Select, Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { SettingSection } from "../../components/SettingSection";
import { LANGUAGES } from "../../i18n/languages";
import { UpdateRow } from "../update/UpdateRow";
import { TextField } from "./fields";
import type { SectionProps } from "./section-props";
import { useAutostart } from "./use-autostart";

/** 语言放在最前面：看不懂当前语言的用户需要一眼找到它。 */
export function GeneralSection({ settings, save }: SectionProps) {
  const { t, i18n } = useTranslation();
  const autostart = useAutostart();
  return (
    <SettingSection title={t("settings.general")}>
      <SettingRow id="language" label={t("settings.language")}>
        <Select
          id="language"
          value={i18n.language}
          onChange={(event) => void i18n.changeLanguage(event.target.value)}
        >
          {LANGUAGES.map(({ id, name }) => (
            <option key={id} value={id} lang={id}>
              {name}
            </option>
          ))}
        </Select>
      </SettingRow>
      <SettingRow
        id="autostart"
        label={t("settings.autostart")}
        hint={autostart.error ?? t("settings.autostartHint")}
      >
        <Switch
          id="autostart"
          checked={autostart.enabled}
          disabled={autostart.busy}
          onCheckedChange={(enabled) => void autostart.change(enabled)}
        />
      </SettingRow>
      <SettingRow
        id="codex-path"
        label={t("settings.codexPath")}
        hint={t("settings.codexPathHint")}
      >
        <TextField
          id="codex-path"
          value={settings.codex_path ?? ""}
          onCommit={(path) => void save({ codex_path: path.trim() || null })}
        />
      </SettingRow>
      <UpdateRow />
    </SettingSection>
  );
}
