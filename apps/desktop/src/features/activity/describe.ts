import type { EventKind } from "@cac/shared";

import { fill } from "../../i18n";
import type { Messages } from "../../i18n/en";

/** 把结构化的日志转换为当前语言的描述。 */
export function describeEvent(kind: EventKind, t: Messages): string {
  switch (kind.type) {
    case "interrupted":
    case "not_recoverable":
      return fill(t.events[kind.type], t.failure[kind.category]);
    case "gave_up":
      return fill(t.events.gave_up, kind.attempts);
    case "resume_failed":
      return fill(t.events.resume_failed, kind.error);
    case "resume_requested":
      return fill(
        kind.native_goal ? t.events.goal_requested : t.events.message_requested,
        t.events[kind.channel],
      );
    default:
      return t.events[kind.type];
  }
}
