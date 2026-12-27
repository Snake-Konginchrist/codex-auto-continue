# Compatibility

[简体中文](matrix.zh-CN.md)

As of version 0.1.0, December 2026.

## Systems

| System        | Service and command line                                 | Desktop app                   | Start at login     |
| ------------- | -------------------------------------------------------- | ----------------------------- | ------------------ |
| macOS (arm64) | Tested on macOS 27, including the integration tests      | Built and started on macOS 27 | Written, not tried |
| macOS (Intel) | Not tried                                                | Not tried                     | Written, not tried |
| Linux         | Automated tests in CI                                    | Compiled in CI, never opened  | Written, not tried |
| Windows       | Automated tests in CI, without the tests that need Codex | Compiled in CI, never opened  | Written, not tried |

The [CI results](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml)
show the current state.

On Linux, prefer the `deb` or `rpm` package. The programs in an AppImage are only available while it is open, so the
background service and start at login may not work after you close the app.

In-app updates have been rehearsed on macOS with test builds. They were not tried on Linux or Windows.

## Codex

| Codex                                  | State                                                                            |
| -------------------------------------- | -------------------------------------------------------------------------------- |
| CLI 0.180.0                            | All integration tests pass                                                       |
| ChatGPT Desktop with 0.180.0-alpha.5.1 | Its sessions and usage are read correctly. Resuming inside the app was not tried |
| Older versions                         | Not tried. Goals, the queue and `ordinaryUsageAllowed` may be missing            |

The queue needs the experimental interface of the app-server. If Codex removes or changes it, sessions
that are open elsewhere can no longer be resumed, while closed sessions are not affected.

## Accounts

| Account                    | How waiting ends                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------- |
| ChatGPT plan               | Codex reports that included usage is allowed                                          |
| API key or custom provider | There is no plan usage to ask about, so attempts are spaced out and limited in number |

## Where Codex is looked for

The `codex_path` setting, then `PATH`, then the usual install folders, and finally the copy inside
ChatGPT Desktop (macOS only). If `codex_path` is set but does not exist, nothing else is tried.
