import { Button } from "@cac/ui";
import { ExternalLink } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { loadBackend } from "../../api";
import { SettingRow } from "../../components/SettingRow";
import { AUTHOR, LINKS } from "./links";

/** 作者信息与联系方式。后台服务没有运行时也能打开，便于用户求助。 */
export function AboutPage() {
  const { t } = useTranslation();
  const [version, setVersion] = useState("");

  useEffect(() => {
    void loadBackend()
      .then((backend) => backend.getAppVersion())
      .then(setVersion);
  }, []);

  const open = (url: string) =>
    void loadBackend()
      .then((backend) => backend.openLink(url))
      // 地址已显示在页面上，用户仍可自行访问。
      .catch((error: unknown) => console.warn("cannot open the link", error));

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-5 py-5">
      <h1 className="text-base font-medium">Codex Auto Continue</h1>
      <p className="mt-1 text-muted-foreground">{t("about.description")}</p>
      <p className="mt-3">{t("about.author", { name: AUTHOR })}</p>
      <p className="text-xs text-muted-foreground">
        {t("update.current", { version })} · {t("about.license")}
      </p>
      <div className="mt-4 divide-y divide-border border-t border-border">
        {LINKS.map(({ id, url }) => (
          <SettingRow key={id} label={t(`about.${id}`)} hint={url.replace("https://", "")}>
            <Button
              variant="outline"
              aria-label={`${t("about.open")}: ${t(`about.${id}`)}`}
              onClick={() => open(url)}
            >
              <ExternalLink />
              {t("about.open")}
            </Button>
          </SettingRow>
        ))}
      </div>
    </div>
  );
}
