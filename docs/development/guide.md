# Development guide

[简体中文](guide.zh-CN.md)

## Set up

You need Rust 1.90 or later, Node.js 22.12 or later, pnpm, and the
[Tauri system packages](https://v2.tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm desktop
```

`pnpm desktop` builds the service and opens the app. To work on the interface alone, run `pnpm dev` and
open <http://localhost:1420> in a browser. It then uses made-up data.

Set `CODEX_AUTO_CONTINUE_HOME` to a temporary folder to keep a development service apart from the one
you use. Set `CODEX_HOME` as well if it should not see your real sessions.

## Checks

```bash
pnpm check
```

| Check                                   | Command                                            |
| --------------------------------------- | -------------------------------------------------- |
| Line limit, import cycles, unused code  | `pnpm check:lines`, `check:cycles`, `check:unused` |
| Front-end format, lint, types and tests | `pnpm format:check`, `lint`, `typecheck`, `test`   |
| Rust format, lint and tests             | `cargo fmt --check`, `cargo clippy`, `cargo test`  |

Cargo does not allow cycles between crates, so only the front end needs a cycle check. CI also looks for
unused Rust dependencies with `cargo machete`.

## Tests

| Where                          | What it covers                                                 |
| ------------------------------ | -------------------------------------------------------------- |
| Next to the code               | Small pure functions                                           |
| `crates/recovery/tests`        | Recovery policy                                                |
| `crates/application/tests`     | The engine, with a fake client and a clock that the test moves |
| `tests/tests/recovery.rs`      | Real Codex processes with a mock model server                  |
| `apps/daemon/tests/service.rs` | The whole service, including a restart in the middle of a goal |

The last two need Codex. Without it they are skipped, unless `REQUIRE_CODEX=1` is set. They take about
15 seconds, use a temporary `CODEX_HOME` and cost no allowance.

CI installs the latest Codex on every run, so it can start to fail without a change in this repository.
The log shows which version was used.

## Translations

The texts are in `apps/desktop/src/i18n/locales`, one JSON file per language, in the format of
[i18next](https://www.i18next.com). English is the reference: a wrong key fails the type check, and tests
find missing texts, plural forms and placeholders.

To add a language, copy `en.json`, translate it, and register it in `languages.ts` and `index.ts` next to it.

Only English and Simplified Chinese are maintained by the project itself. The other languages were
translated with AI and have not been checked by native speakers, so corrections are welcome.

## Files at run time

The service keeps its settings, database, log and socket in one folder:

- macOS: `~/Library/Application Support/codex-auto-continue`
- Linux: `~/.local/share/codex-auto-continue`
- Windows: `%LOCALAPPDATA%\codex-auto-continue\data`

Set `RUST_LOG=debug` for a more detailed `daemon.log`.

## Release

1. Update the version in `Cargo.toml`, and add a section with the version and date to both changelogs.
2. Push a tag such as `v0.1.0`. The release workflow checks that the versions match, runs all of CI, and
   builds the installers. If every system succeeds, it creates one draft with the notes from the changelog.
3. Test the installers, then publish the draft.

To run the workflow again for the same tag, delete its draft first. Starting the workflow by hand from a
branch builds the installers without creating a release.

Installed apps find the new version once the draft is published, because they read `latest.json` from the
latest public release.

The workflow needs these repository secrets:

| Secret                                                            | Purpose                              |
| ----------------------------------------------------------------- | ------------------------------------ |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Sign updates                         |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`                 | Developer ID Application certificate |
| `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_P8`           | Notarization                         |

The public key that verifies updates is in `tauri.conf.json`. If the private key is lost, installed apps can
no longer be updated. Local builds do not need any of these: they get an ad hoc signature and no update
files. The Windows installer is not signed.
