# Project rules

[简体中文](AGENTS.zh-CN.md)

Rules for everyone who changes this repository, people and coding agents alike.

## Technology

- Core: Rust (edition 2024), Tokio, SQLite through SQLx, Clap, Serde, tracing
- Desktop: Tauri 2, React, strict TypeScript, Vite, Tailwind CSS, shadcn/ui conventions, Zustand, i18next
- Tooling: Cargo workspace, pnpm workspace, GitHub Actions

TypeScript stays on 6.0 until `typescript-eslint` supports a newer version.

## Structure

| Path                             | Responsibility                                                | May depend on         |
| -------------------------------- | ------------------------------------------------------------- | --------------------- |
| `crates/domain`                  | Models, task state machine, ports. No input or output         | nothing internal      |
| `crates/recovery`                | Pure policy: classify, plan, time                             | domain                |
| `crates/application`             | Use cases: monitor, track, dispatch, user commands            | domain, recovery      |
| `crates/storage`                 | SQLite repository                                             | domain                |
| `crates/config`                  | Settings file                                                 | domain                |
| `crates/ipc`                     | Local protocol, server and client                             | domain                |
| `crates/platform`                | Paths, finding programs, start at login, notifications, sleep | nothing internal      |
| `crates/notify`                  | System notifications and pushes                               | domain, platform      |
| `crates/adapters/codex`          | Codex app-server protocol                                     | domain                |
| `apps/daemon`                    | Assembles everything. The only process with business logic    | all crates            |
| `apps/cli`                       | Command line client                                           | domain, ipc, platform |
| `apps/desktop`                   | Desktop client                                                | ipc, platform         |
| `packages/shared`, `packages/ui` | Shared front-end types, helpers and components                | nothing in `apps`     |
| `tests`                          | Integration tests with a real Codex                           | adapter, domain       |
| `skills`                         | Skill that teaches other agents to use the command line       | nothing internal      |

## Design rules

1. One responsibility per module. High cohesion, low coupling, no circular dependencies.
2. Business logic depends on the ports in `crates/domain/src/port.rs`, never on an implementation.
3. Operating system differences belong in `crates/platform`, or in `endpoint.rs` for IPC.
4. Codex details belong in `crates/adapters/codex`. Do not match on error messages: use structured
   codes.
5. Do not hard-code paths, client versions, window lengths or recovery messages in business logic.
6. Do not create empty crates or abstractions for features that do not exist.
7. The desktop app reaches Tauri only through `apps/desktop/src/api`.
8. Every feature must work on macOS, Windows and Linux. Say plainly in the compatibility document what
   was not tried.
9. Push formats follow the official documentation of each service, linked in
   `docs/guides/notifications.md`. Do not add a service without it.

## Behavior that must not change by accident

- Never resume a session the user stopped, or one whose failure is not recognized.
- Never approve anything on behalf of the user.
- Trust `ordinaryUsageAllowed`. Do not infer recovery from percentages or reset times when it is
  present.
- Keep "native goal" and "message" recovery distinct in code, logs and interface.
- Read the session again right before resuming it, and stop if it has moved on.
- Never record message contents, and never send session titles or contents to a push service.

## Code style

- **At most 300 lines per handwritten source file**, blank lines and comments included; aim for 100
  to 200. Split by responsibility. Do not compress code to fit. `pnpm check:lines` enforces this.
- **Comments are in Simplified Chinese; names are in English.** Each module and public item has a
  doc comment. Explain why, the edge cases and the concurrency rules, not what the line does.
- Text shown by the service and the command line is English. Notifications are the exception: their texts are
  in `crates/notify/messages.json`, in every language of the app. The desktop app is translated
  with i18next: one JSON file per language in `apps/desktop/src/i18n/locales`. Never put visible text in
  a component, and update every language together. Tests check for missing texts.
- No `unwrap`, `expect` or `panic` outside tests. No `any`. Recoverable errors have their own type.

## Reference projects

Third-party sources live in `references/`, which Git ignores except for its README. Clone them with
`--depth 1`, record address, license, commit and purpose in `references/README.md`, never run their
scripts, never depend on them and never copy their code.

## Documentation

English is the default. Every document has a Chinese version with the suffix `.zh-CN.md`. Update both.
State plainly what has not been tested.

Update the documentation in the same change as the feature. When the interface changes, also take the
screenshots in `docs/images` again, in both languages and only with the demo data that `pnpm dev` shows.

## Before you commit

```bash
pnpm check
```

This runs every check that CI runs, except the search for unused Rust dependencies (`cargo machete`). The integration tests need Codex, use a temporary `CODEX_HOME`
and a local mock model server, and cost no allowance. See the
[development guide](docs/development/guide.md).
