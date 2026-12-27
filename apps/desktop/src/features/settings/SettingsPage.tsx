import { Select, Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { LANGUAGES } from "../../i18n/languages";
import { useService } from "../../stores/service";
import { UpdateRow } from "../update/UpdateRow";
import { NumberField, TextField } from "./fields";
import { useAutostart } from "./use-autostart";

export function SettingsPage() {
  const { t, i18n } = useTranslation();
  const settings = useService((state) => state.settings);
  const save = useService((state) => state.saveSettings);
  const autostart = useAutostart();
  if (!settings) return null;

  return (
    <div className="min-h-0 flex-1 divide-y divide-border overflow-y-auto px-5 py-2">
      <SettingRow id="enabled" label={t("settings.enabled")} hint={t("settings.enabledHint")}>
        <Switch
          id="enabled"
          checked={settings.enabled}
          onCheckedChange={(enabled) => void save({ enabled })}
        />
      </SettingRow>
      <SettingRow
        id="auto-enroll"
        label={t("settings.autoEnroll")}
        hint={t("settings.autoEnrollHint")}
      >
        <Switch
          id="auto-enroll"
          checked={settings.auto_enroll}
          onCheckedChange={(auto_enroll) => void save({ auto_enroll })}
        />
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
      <SettingRow id="message" label={t("settings.message")} hint={t("settings.messageHint")}>
        <TextField
          id="message"
          value={settings.resume_message}
          onCommit={(resume_message) => void save({ resume_message })}
        />
      </SettingRow>
      <SettingRow id="max-concurrent" label={t("settings.maxConcurrent")}>
        <NumberField
          id="max-concurrent"
          value={settings.max_concurrent}
          onCommit={(max_concurrent) => void save({ max_concurrent })}
        />
      </SettingRow>
      <SettingRow id="max-attempts" label={t("settings.maxAttempts")}>
        <NumberField
          id="max-attempts"
          value={settings.max_attempts}
          onCommit={(max_attempts) => void save({ max_attempts })}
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
      <UpdateRow />
    </div>
  );
}
