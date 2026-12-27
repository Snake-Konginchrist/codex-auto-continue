/** 与语言无关的时间计算。 */

/** 把剩余时间格式化为 `4d 20h`、`1:02:03` 或 `4:05`；已过期时返回 `0:00`。 */
export function countdown(target: string, now: number): string {
  const total = Math.max(0, Math.round((Date.parse(target) - now) / 1000));
  const hours = Math.floor(total / 3600);
  if (hours >= 24) return `${Math.floor(hours / 24)}d ${hours % 24}h`;
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = String(total % 60).padStart(2, "0");
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${seconds}`
    : `${minutes}:${seconds}`;
}

/** 额度窗口的简短名称，例如 `5h`、`7d`。长度由服务端决定，不假设固定取值。 */
export function windowName(minutes: number | null): string {
  if (minutes === null) return "–";
  if (minutes % 1440 === 0) return `${minutes / 1440}d`;
  return minutes % 60 === 0 ? `${minutes / 60}h` : `${minutes}m`;
}
