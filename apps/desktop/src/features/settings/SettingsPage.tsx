import { Button, Switch } from "@cac/ui";

import { type Language, useLanguage, useMessages } from "../../i18n";
import { useService } from "../../stores/service";
import { NumberField, SettingRow, TextField } from "./fields";
import { useAutostart } from "./use-autostart";

const LANGUAGES: { id: Language; name: string }[] = [
  { id: "zh", name: "简体中文" },
  { id: "en", name: "English" },
];

export function SettingsPage() {
  const t = useMessages().settings;
  const settings = useService((state) => state.settings);
  const save = useService((state) => state.saveSettings);
  const autostart = useAutostart();
  const { language, setLanguage } = useLanguage();
  if (!settings) return null;

  return (
    <div className="min-h-0 flex-1 divide-y divide-border overflow-y-auto px-5 py-2">
      <SettingRow id="enabled" label={t.enabled} hint={t.enabledHint}>
        <Switch
          id="enabled"
          checked={settings.enabled}
          onCheckedChange={(enabled) => void save({ enabled })}
        />
      </SettingRow>
      <SettingRow id="auto-enroll" label={t.autoEnroll} hint={t.autoEnrollHint}>
        <Switch
          id="auto-enroll"
          checked={settings.auto_enroll}
          onCheckedChange={(auto_enroll) => void save({ auto_enroll })}
        />
      </SettingRow>
      <SettingRow id="autostart" label={t.autostart} hint={autostart.error ?? t.autostartHint}>
        <Switch
          id="autostart"
          checked={autostart.enabled}
          disabled={autostart.busy}
          onCheckedChange={(enabled) => void autostart.change(enabled)}
        />
      </SettingRow>
      <SettingRow id="message" label={t.message} hint={t.messageHint}>
        <TextField
          id="message"
          value={settings.resume_message}
          onCommit={(resume_message) => void save({ resume_message })}
        />
      </SettingRow>
      <SettingRow id="max-concurrent" label={t.maxConcurrent}>
        <NumberField
          id="max-concurrent"
          value={settings.max_concurrent}
          onCommit={(max_concurrent) => void save({ max_concurrent })}
        />
      </SettingRow>
      <SettingRow id="max-attempts" label={t.maxAttempts}>
        <NumberField
          id="max-attempts"
          value={settings.max_attempts}
          onCommit={(max_attempts) => void save({ max_attempts })}
        />
      </SettingRow>
      <SettingRow id="codex-path" label={t.codexPath} hint={t.codexPathHint}>
        <TextField
          id="codex-path"
          value={settings.codex_path ?? ""}
          onCommit={(path) => void save({ codex_path: path.trim() || null })}
        />
      </SettingRow>
      <SettingRow label={t.language}>
        <div className="flex gap-1">
          {LANGUAGES.map(({ id, name }) => (
            <Button
              key={id}
              variant={language === id ? "outline" : "ghost"}
              aria-pressed={language === id}
              onClick={() => setLanguage(id)}
            >
              {name}
            </Button>
          ))}
        </div>
      </SettingRow>
    </div>
  );
}
