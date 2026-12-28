import { Switch } from "@cac/ui";
import { useTranslation } from "react-i18next";

import { SettingRow } from "../../components/SettingRow";
import { SettingSection } from "../../components/SettingSection";
import { ActiveHoursRow } from "./ActiveHoursRow";
import { NumberField, TextField } from "./fields";
import type { SectionProps } from "./section-props";

export function RecoverySection({ settings, save }: SectionProps) {
  const { t } = useTranslation();
  return (
    <SettingSection title={t("settings.recovery")}>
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
      <SettingRow id="message" label={t("settings.message")} hint={t("settings.messageHint")}>
        <TextField
          id="message"
          value={settings.resume_message}
          onCommit={(resume_message) => void save({ resume_message })}
        />
      </SettingRow>
      <ActiveHoursRow settings={settings} save={save} />
      <SettingRow id="reserve" label={t("settings.reserve")} hint={t("settings.reserveHint")}>
        <NumberField
          id="reserve"
          min={0}
          max={90}
          value={settings.reserve_percent}
          onCommit={(reserve_percent) => void save({ reserve_percent })}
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
        id="keep-awake"
        label={t("settings.keepAwake")}
        hint={t("settings.keepAwakeHint")}
      >
        <Switch
          id="keep-awake"
          checked={settings.keep_awake}
          onCheckedChange={(keep_awake) => void save({ keep_awake })}
        />
      </SettingRow>
    </SettingSection>
  );
}
