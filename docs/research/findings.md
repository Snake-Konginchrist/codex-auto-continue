# How recovery was researched and verified

[简体中文](findings.zh-CN.md)

Checked in December 2026 with Codex CLI 0.180.0, the copy bundled with ChatGPT Desktop
(0.180.0-alpha.5.1), and the [Codex source](https://github.com/openai/codex) at commit `fbcfc5c`.

Behavior was tested with real Codex processes in a temporary `CODEX_HOME` and a local server that
imitates the model service. The same scenarios now run in `tests/tests/recovery.rs`.

## 1. Knowing that a usage limit stopped the work

`thread/turns/list` returns the last turn with its status and `error.codexErrorInfo`. A usage limit
is `usageLimitExceeded`. Network, server, policy and sign-in problems have codes of their own. Another
process can read them after the app that ran the turn has gone.

A turn can also be `completed` although the limit was reached, when it happens while Codex compacts
the conversation after answering. Then only the goal status `usageLimited` shows it.

For the end of the wait, `account/rateLimits/read` returns `ordinaryUsageAllowed`. The Codex source
says that clients must not infer recovery from percentages or reset times, so this project uses reset
times only to choose when to ask. If the field is missing, it falls back to the windows, and a wrong
guess leads to one more failed attempt and another wait.

## 2. Resuming the original session

| Situation                         | Result                                                         |
| --------------------------------- | -------------------------------------------------------------- |
| Session not open, `thread/resume` | Works. Model, approval policy and reasoning effort are kept    |
| Session open in another process   | `thread/resume` is refused: it "already has an active writer"  |
| Session open, `thread/queue/add`  | The process that has it open ran the message after 9.3 seconds |

The queue is stored in the shared database, and each app-server checks it about every 10 seconds. This
is what the official `codex queue` command uses.

The refusal has no error code of its own. A session that can be read but not loaded is treated as open
elsewhere, so no error text has to be matched.

## 3. Restoring a native goal

Codex changes a goal when a turn fails: to `usageLimited` for a usage limit, and to `blocked` for any
other error. It never sets the goal back by itself.

| Action                                                     | Result                                                    |
| ---------------------------------------------------------- | --------------------------------------------------------- |
| Load the session only                                      | Nothing runs; the goal stays `usageLimited`               |
| Load it, then `thread/goal/set` with status `active`       | Codex runs turn after turn without a message              |
| Session open elsewhere, set the status only                | Nothing runs in 13 seconds, although the goal is `active` |
| Session open elsewhere, set the status and queue a message | That process runs the message, then continues the goal    |

So reactivating a goal is a different operation from sending "continue". A message alone runs one turn
and leaves the goal stopped.

`blocked` has two meanings: a turn failed, or the model decided it cannot go on. Codex writes the first
during the failed turn. The goal is resumed only if its update time is not earlier than the start of
that turn.

### Persistent mode

In Codex 0.180.0, `/persistent` selects a reasoning effort named `persistent`. It is a session setting
and not a state that stops, so there is nothing to restore. A test confirmed that it is kept when a
session is loaded again, as long as the caller does not override it. This project never does.

## 4. Listing every session

By default `thread/list` also inspects the session files on every call. For 717 real sessions this took about 14
seconds, too long to repeat every 30 seconds. With `useStateDbOnly` it answers from the index, in 0.04
seconds. The default also returned some sessions twice across pages, so duplicates are dropped.

## 5. Usage of another account

An app-server keeps the credentials it read at the start. After switching accounts it goes on reporting the old
account, so the service reconnects when the credentials file changes.

The windows differ between plans: a `prolite` account returned only a 7-day window as `primary` and no
`secondary`. The interface shows what the server returns and assumes no fixed windows.

## 6. Starting a usage window

A thread started with `ephemeral` runs a turn but is not stored: it does not appear in `thread/list`. The
integration tests check this.

## What the protocol cannot tell

- "Stopped by the user", "the process crashed" and "running in another process" all appear as
  `interrupted` to an outside reader. The first must never be resumed, so none of them is, unless the
  background service ran the turn itself.
- There is no notification for another process. The service has to poll.

## Not verified

- Whether ChatGPT Desktop picks up a queued message. A real session that was open in another Codex was resumed
  through the queue on 2026-12-28 after a usage limit, see [compatibility](../compatibility/matrix.md), but the
  log does not say which app had it open.
- How an account with a 5-hour window reports a window that has not started. The service expects no usage and a
  reset time one full window away.
