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
    end
    A -->|read state, queue messages| M[Monitor app-server]
    A -->|run a closed session| O[One app-server per session]
    M -.->|shared Codex database| X[ChatGPT Desktop or terminal]
```

## One scheduling pass

The engine makes a pass every 30 seconds, and right after a user action.

1. **Monitor.** List recent sessions and read those that changed. An interruption with a
   recoverable cause gets a time for its next check.
2. **Track.** Look at sessions being resumed. Only an observed new turn that ends normally counts as
   a success.
3. **Dispatch.** For sessions whose time has come, check usage, read the session again, then resume
   it if a slot is free.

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
