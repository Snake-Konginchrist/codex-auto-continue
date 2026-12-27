import { Input } from "@cac/ui";
import { type KeyboardEvent, type ReactNode, useState } from "react";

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

interface TextFieldProps {
  id: string;
  value: string;
  onCommit: (value: string) => void;
}

/** 失去焦点或按下回车时才提交，避免每次按键都写入配置文件。 */
export function TextField({ id, value, onCommit }: TextFieldProps) {
  // 编辑期间保留草稿，不受后台定时刷新影响；为空表示没有在编辑。
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    if (draft !== null && draft !== value) onCommit(draft);
    setDraft(null);
  };
  return (
    <Input
      id={id}
      className="max-w-64"
      value={draft ?? value}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={blurOnEnter}
    />
  );
}

interface NumberFieldProps {
  id: string;
  value: number;
  onCommit: (value: number) => void;
}

/** 只提交正整数，无效输入会还原为当前值。 */
export function NumberField({ id, value, onCommit }: NumberFieldProps) {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    const parsed = Number(draft);
    if (draft !== null && Number.isInteger(parsed) && parsed > 0 && parsed !== value) {
      onCommit(parsed);
    }
    setDraft(null);
  };
  return (
    <Input
      id={id}
      type="number"
      min={1}
      className="w-20 text-right tabular-nums"
      value={draft ?? String(value)}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={blurOnEnter}
    />
  );
}

function blurOnEnter(event: KeyboardEvent<HTMLInputElement>) {
  if (event.key === "Enter") event.currentTarget.blur();
}
