import type { ReactNode } from "react";

interface SettingRowProps {
  /** 对应控件的 ID；一组控件没有单一焦点时省略。 */
  id?: string;
  label: string;
  hint?: string;
  children: ReactNode;
}

export function SettingRow({ id, label, hint, children }: SettingRowProps) {
  return (
    <div className="flex items-center justify-between gap-6 py-3">
      <div className="min-w-0">
        {id ? <label htmlFor={id}>{label}</label> : <span>{label}</span>}
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </div>
      {children}
    </div>
  );
}
