# Related projects

[简体中文](related-projects.zh-CN.md)

Reviewed in December 2026 by reading their documentation and source. None of them was run, and no code
was copied. Commits and licenses are listed in [references/README.md](../../references/README.md).

| Project                                                                                                     | How it resumes                                                     | What this project took from it                                                   |
| ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------- |
| [openai/codex](https://github.com/openai/codex)                                                             | The official source                                                | Error codes, goal states, session lock and message queue                         |
| [boyso/codex-reset](https://github.com/boyso/codex-reset)                                                   | app-server, or keyboard input into the desktop app                 | The idea of showing usage and interrupted sessions together                      |
| [songyb111-gachon/codex-auto-resume-windows](https://github.com/songyb111-gachon/codex-auto-resume-windows) | The official queue, for sessions that are open                     | Not retrying unknown failures; avoiding duplicate messages                       |
| [progressrdx/codex-auto-resume](https://github.com/progressrdx/codex-auto-resume)                           | Internal messages of the desktop app, for one chosen task          | Relying on internal messages breaks: a desktop update removed them               |
| [wd-moo/codex-quota-resume](https://github.com/wd-moo/codex-quota-resume)                                   | Reads session logs, then types into the window                     | Checking that work really went on instead of assuming the message arrived        |
| [qxd-ljy/codex-goal-auto-retry-build](https://github.com/qxd-ljy/codex-goal-auto-retry-build)               | A patched Codex that keeps goals active after errors               | How a goal becomes blocked. Usage limits still stop it there                     |
| [lutzkind/codex-auto-resume](https://github.com/lutzkind/codex-auto-resume)                                 | `codex exec resume` after the reset time. Retired in November 2026 | It failed when a terminal still had the session open, so two channels are needed |

`Lay-quq/codex-auto-runner` was also on the list, but the repository was not available.

## What is different here

- Closed and open sessions are both handled, by choosing between two channels.
- Goals are reactivated and not only sent a message.
- It is written for macOS, Linux and Windows, with a service that does not depend on a window.
