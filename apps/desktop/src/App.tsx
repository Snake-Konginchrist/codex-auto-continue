import { useEffect, useState } from "react";

import { ErrorBanner } from "./components/ErrorBanner";
import { ServiceNotice } from "./components/ServiceNotice";
import { type Page, Sidebar } from "./components/Sidebar";
import { AboutPage } from "./features/about/AboutPage";
import { ActivityList } from "./features/activity/ActivityList";
import { SessionsPage } from "./features/sessions/SessionsPage";
import { SettingsPage } from "./features/settings/SettingsPage";
import { UpdateBanner } from "./features/update/UpdateBanner";
import { useUpdateCheck } from "./features/update/use-update-check";
import { useUpdateNotice } from "./features/update/use-update-notice";
import { useServiceLanguage } from "./i18n/use-service-language";
import { useTrayLabels } from "./i18n/use-tray-labels";
import { useService } from "./stores/service";

const REFRESH_MS = 2000;

/** 后台服务独立运行，窗口打开期间定时同步其状态。 */
function useServiceSync() {
  const start = useService((state) => state.start);
  const refresh = useService((state) => state.refresh);
  useEffect(() => {
    void start();
    const timer = setInterval(() => void refresh(), REFRESH_MS);
    return () => clearInterval(timer);
  }, [start, refresh]);
}

export function App() {
  const [page, setPage] = useState<Page>("sessions");
  const connected = useService((state) => state.status !== null && !state.connectionError);
  useServiceSync();
  useTrayLabels();
  useServiceLanguage();
  useUpdateCheck();
  useUpdateNotice();

  return (
    <div className="flex h-full">
      <Sidebar page={page} onNavigate={setPage} />
      <main className="flex min-w-0 flex-1 flex-col">
        <UpdateBanner />
        <ErrorBanner />
        {connected || page === "about" ? <PageContent page={page} /> : <ServiceNotice />}
      </main>
    </div>
  );
}

function PageContent({ page }: { page: Page }) {
  switch (page) {
    case "sessions":
      return <SessionsPage />;
    case "activity":
      return <ActivityList />;
    case "settings":
      return <SettingsPage />;
    case "about":
      return <AboutPage />;
  }
}
