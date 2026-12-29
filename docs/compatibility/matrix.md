# Compatibility

[简体中文](matrix.zh-CN.md)

As of version 0.3.0, December 2026.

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

## New in 0.3.0

| Feature                                  | macOS (arm64)                                                                                     | Windows and Linux                     |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------- |
| Hours, model and text of window messages | Tested with a mock model server; the list of models was read from a real account                  | Tested in CI, the model on Linux only |
| No second Dock icon after an update      | The order of exit and start is tested. A real update to a later version has not been possible yet | Not affected                          |
| Skill for other agents                   | The read-only commands were run against the installed app. No agent on a phone has been tried     | Not tried                             |

## New in 0.2.0

| Feature                       | macOS (arm64)                                                      | Windows and Linux                         |
| ----------------------------- | ------------------------------------------------------------------ | ----------------------------------------- |
| Listing every session         | Tested, with 721 real sessions and with 105 in an integration test | Tested in CI on Linux only                |
| Noticing an account switch    | Tested with a simulated app-server                                 | Same test in CI on Linux only             |
| Keeping usage windows running | The message was tested with a mock model server                    | The message is tested in CI on Linux only |
| System notifications          | The system accepted one; that it appeared was not checked          | Not tried                                 |
| Preventing sleep              | Written, not tried                                                 | Not tried                                 |
| Push services                 | Tested with a local server, never with a real account              | Automated tests in CI                     |

**Keeping windows running has not been tried on an account with a 5-hour window.** The account used for
development has only a 7-day window, which had already started. How such an account reports a window that has
not started is an assumption.

## Codex

| Codex                                  | State                                                                                          |
| -------------------------------------- | ---------------------------------------------------------------------------------------------- |
| CLI 0.180.0                            | All integration tests pass                                                                     |
| ChatGPT Desktop with 0.180.0-alpha.5.1 | Its sessions and usage are read correctly. Not known whether it has picked up a queued message |
| Older versions                         | Not tried. Goals, the queue and `ordinaryUsageAllowed` may be missing                          |

The queue needs the experimental interface of the app-server. If Codex removes or changes it, sessions
that are open elsewhere can no longer be resumed, while closed sessions are not affected.

### Used for real

On 2026-12-28, version 0.1.0 resumed a real session on macOS. A usage limit had stopped its native goal, and
the session was open in another Codex. About two hours later the service reactivated the goal through the
queue. The other Codex went on within about 30 seconds and finished 4 minutes later. This is taken from the
service log, which does not say which app had the session open.

## Accounts

| Account                    | How waiting ends                                                                      |
| -------------------------- | ------------------------------------------------------------------------------------- |
| ChatGPT plan               | Codex reports that included usage is allowed                                          |
| API key or custom provider | There is no plan usage to ask about, so attempts are spaced out and limited in number |

## Where Codex is looked for

The `codex_path` setting, then `PATH`, then the usual install folders, and finally the copy inside
ChatGPT Desktop (macOS only). If `codex_path` is set but does not exist, nothing else is tried.
