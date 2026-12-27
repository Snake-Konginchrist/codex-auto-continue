import type { ComponentProps } from "react";

import { cn } from "./cn";

/** 使用系统原生的下拉列表，键盘操作与无障碍支持由系统提供。 */
export function Select({ className, ...props }: ComponentProps<"select">) {
  return (
    <select
      className={cn(
        "h-8 rounded-md border border-border bg-card px-2 text-[13px] outline-none focus-visible:ring-2 focus-visible:ring-ring",
        className,
      )}
      {...props}
    />
  );
}
