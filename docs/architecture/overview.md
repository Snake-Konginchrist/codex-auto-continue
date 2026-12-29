# Architecture

[简体中文](overview.zh-CN.md)

One background service holds all business logic. The desktop app and the command line are clients.

```mermaid
flowchart LR
    GUI[Desktop app] -->|local IPC| D
    CLI[Command line] -->|local IPC| D
    subgraph D[Background service]
        E[Engine] --> P[Recovery policy]
        E --> S[(SQLite)]
        E --> A[Codex adapter]
        E --> N[Notifications]
    end
    A -->|read state, queue messages| M[Monitor app-server]
    A -->|run a closed session| O[One app-server per session]
    M -.->|shared Codex database| X[ChatGPT Desktop or terminal]
```

## One scheduling pass

The engine makes a pass every 30 seconds, right after a user action, and within about 3 seconds after you
switch Codex accounts.

1. **Monitor.** List all sessions and read those that changed. An interruption with a
   recoverable cause gets a time for its next check.
2. **Track.** Look at sessions being resumed. Only an observed new turn that ends normally counts as
   a success.
3. **Keep usage windows running**, if the user turned it on and a window has not started.
4. **Dispatch.** For sessions whose time has come, check usage, read the session again, then resume
   it if a slot is free.

Outside the chosen hours, or when less usage is left than the user wants to keep, step 4 is on hold. Sessions
stay due and the interface shows the reason. A recovery that the user asks for is not held back.

## Task states

```mermaid
stateDiagram-v2
    [*] --> watching
    watching --> waiting_quota: usage limit
    watching --> waiting_retry: network or server failure
    waiting_retry --> waiting_quota: usage used up meanwhile
    waiting_quota --> resuming: usage allowed
    waiting_retry --> resuming: backoff over
    resuming --> running: new turn seen
    resuming --> waiting_retry: nobody reacted
    running --> watching: finished
    running --> waiting_quota: next limit
    watching --> needs_attention: cause not recoverable
    waiting_retry --> needs_attention: too many attempts
    needs_attention --> watching: user or new activity
```

Any state can also become `paused`. The rules are in `crates/domain/src/task_state.rs`.

## Two channels

Codex lets one process write to a session at a time and guards this with a lock.

- **Owned.** Nobody has the session open. The service starts a separate app-server for it, and ends
  it when the work stops so the lock is released at once.
- **Handed off.** Another process has the session open. The service changes the goal if there is
  one, then puts a message in Codex's own queue. The process that has the session open runs it.

The adapter tries the first channel. If Codex refuses to load a session that can be read, it uses
the second.

## Switching accounts

An app-server reads the credentials once, when it starts. The adapter therefore watches the size and dates
of `auth.json`, never its contents, and reconnects when they change. The engine then drops the cached usage
and checks every session that waits for quota again. If Codex keeps credentials in the system keychain, there
is no such file, and a switch is not noticed.

## Usage windows

A window that has not started shows no usage and a reset time that is always one full window away. The engine
then sends one short message in an ephemeral thread, which Codex does not store. If the user chose a session,
the message goes there, but only while that session is idle: after an error it would hide the interruption,
and with an active goal it would start autonomous work. Two messages are at least 15 minutes apart, and the
pause doubles up to 5 hours while no window appears to start. The user can limit the hours, which are separate from
the hours for resuming, and change the text.

A chosen model applies only to the ephemeral thread, because changing the model of a real session would affect its later
turns. The engine compares it with the list from `model/list` before each message and uses the default if the
account cannot use it any more.

## Restart after an update

On macOS, a small shell process waits until the desktop app has exited and then opens the new version. If both ran at the
same time, macOS would treat them as two apps and add a second Dock icon next to the pinned one. The other systems
use the restart of Tauri.

## Notifications

The engine reports only final results, through the `Notifier` port. `crates/notify` shows them on the computer
and, if an address is set, sends them out without the session title. Sending happens in the background and
cannot delay or fail a recovery.

## Concurrency

The scheduler is the only part that starts recoveries. User commands can change tasks at any time.
No lock is held while waiting for Codex. Before saving, the engine checks that the task is unchanged
since it was read, and otherwise drops its own update, so the user always wins.

Every request carries a key made from the failed turn and the attempt number. A message that is
already in the queue is found by that key and not added twice.

## Differences from the first plan

- **One Codex adapter instead of two.** The command line and the desktop app share the same data and
  protocol. What matters is which process has the session open, not which one created it.
- **Scheduling and monitoring are modules of `application`.** As separate crates they would have
  shared all of their state.

## Adding another agent

Implement `AgentClient` from `crates/domain/src/port.rs` in a new crate under `crates/adapters`, map
its errors to `FailureCategory`, and assemble it in `apps/daemon`. The engine then also needs a way
to tell which agent a session belongs to, which does not exist yet.
