import { cn, Input } from "@cac/ui";
import { type KeyboardEvent, useState } from "react";

interface TextFieldProps {
  id: string;
  value: string;
  type?: "text" | "time";
  /** 没有可见标签时，供读屏软件使用的名称。 */
  label?: string;
  placeholder?: string;
  className?: string;
  onCommit: (value: string) => void;
}

/** 失去焦点或按下回车时才提交，避免每次按键都写入配置文件。 */
export function TextField({
  id,
  value,
  type = "text",
  label,
  placeholder,
  className,
  onCommit,
}: TextFieldProps) {
  // 编辑期间保留草稿，不受后台定时刷新影响；为空表示没有在编辑。
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    if (draft !== null && draft !== value) onCommit(draft);
    setDraft(null);
  };
  return (
    <Input
      id={id}
      type={type}
      aria-label={label}
      placeholder={placeholder}
      className={cn("max-w-64", className)}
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
  min?: number;
  max?: number;
  onCommit: (value: number) => void;
}

/** 只提交范围内的整数，无效输入会还原为当前值。 */
export function NumberField({ id, value, min = 1, max, onCommit }: NumberFieldProps) {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    const parsed = Number(draft);
    const valid = Number.isInteger(parsed) && parsed >= min && (max === undefined || parsed <= max);
    // 空白会被转换为 0，不能当作用户输入的数值。
    if (draft?.trim() && valid && parsed !== value) {
      onCommit(parsed);
    }
    setDraft(null);
  };
  return (
    <Input
      id={id}
      type="number"
      min={min}
      max={max}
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
