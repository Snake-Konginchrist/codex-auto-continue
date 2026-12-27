import type { EventKind } from "@cac/shared";
import type { TFunction } from "i18next";

/** 把结构化的日志转换为当前语言的描述。 */
export function describeEvent(kind: EventKind, t: TFunction): string {
  switch (kind.type) {
    case "interrupted":
    case "not_recoverable":
      return t(`events.${kind.type}`, { reason: t(`failure.${kind.category}`) });
    case "gave_up":
      return t("events.gave_up", { count: kind.attempts });
    case "resume_failed":
      return t("events.resume_failed", { reason: kind.error });
    case "resume_requested":
      return t(kind.native_goal ? "events.goal_requested" : "events.message_requested", {
        channel: t(`events.${kind.channel}`),
      });
    default:
      return t(`events.${kind.type}`);
  }
}
