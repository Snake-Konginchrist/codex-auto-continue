import type { ReactNode } from "react";

interface SettingSectionProps {
  title: string;
  children: ReactNode;
}

/** 设置页中的一组选项。 */
export function SettingSection({ title, children }: SettingSectionProps) {
  return (
    <section className="py-3">
      <h2 className="text-xs font-medium text-muted-foreground">{title}</h2>
      <div className="divide-y divide-border">{children}</div>
    </section>
  );
}
