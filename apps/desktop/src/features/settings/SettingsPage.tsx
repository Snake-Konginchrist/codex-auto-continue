import { useService } from "../../stores/service";
import { GeneralSection } from "./GeneralSection";
import { NotificationSection } from "./NotificationSection";
import { RecoverySection } from "./RecoverySection";
import { WindowSection } from "./WindowSection";

export function SettingsPage() {
  const settings = useService((state) => state.settings);
  const save = useService((state) => state.saveSettings);
  if (!settings) return null;
  const props = { settings, save };
  return (
    <div className="min-h-0 flex-1 divide-y divide-border overflow-y-auto px-5">
      <GeneralSection {...props} />
      <RecoverySection {...props} />
      <WindowSection {...props} />
      <NotificationSection {...props} />
    </div>
  );
}
