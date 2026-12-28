import type { Settings } from "@cac/shared";

/** 设置页各部分的共同属性。 */
export interface SectionProps {
  settings: Settings;
  save: (change: Partial<Settings>) => Promise<void>;
}
