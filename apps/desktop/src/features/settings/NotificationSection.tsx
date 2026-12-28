import { Button, Switch } from "@cac/ui";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../../api";
import { toBackendError } from "../../api/backend";
import { SettingRow } from "../../components/SettingRow";
import { SettingSection } from "../../components/SettingSection";
import { TextField } from "./fields";
import type { SectionProps } from "./section-props";

export function NotificationSection({ settings, save }: SectionProps) {
  const { t } = useTranslation();
  const [result, setResult] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const test = async () => {
    setBusy(true);
    setResult(null);
    try {
      const backend = await loadBackend();
      await backend.call({ method: "test_notification" });
      setResult(t("settings.testSent"));
    } catch (error) {
      setResult(toBackendError(error).message);
    }
    setBusy(false);
  };

  return (
    <SettingSection title={t("settings.notifications")}>
      <SettingRow
        id="notify-desktop"
        label={t("settings.notifyDesktop")}
        hint={t("settings.notifyDesktopHint")}
      >
        <Switch
          id="notify-desktop"
          checked={settings.notify_desktop}
          onCheckedChange={(notify_desktop) => void save({ notify_desktop })}
        />
      </SettingRow>
      <SettingRow id="push-url" label={t("settings.pushUrl")} hint={t("settings.pushUrlHint")}>
        <TextField
          id="push-url"
          placeholder="https://"
          value={settings.push_url ?? ""}
          onCommit={(url) => void save({ push_url: url.trim() || null })}
        />
      </SettingRow>
      <SettingRow label={t("settings.test")} hint={result ?? t("settings.testHint")}>
        <Button
          variant="outline"
          disabled={busy || (!settings.notify_desktop && !settings.push_url)}
          onClick={() => void test()}
        >
          {t("settings.testSend")}
        </Button>
      </SettingRow>
    </SettingSection>
  );
}
