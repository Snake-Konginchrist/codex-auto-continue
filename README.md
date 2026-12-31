# Codex Auto Continue

[简体中文](README.zh-CN.md)

[![CI](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml/badge.svg)](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Codex stops when you hit a usage limit, lose the network, or the server fails. Codex Auto Continue
waits until the work can go on, then resumes the same session. It works with the Codex CLI and with
Codex in ChatGPT Desktop, and it can put a stopped `/goal` back into its autonomous loop.

![Interrupted sessions grouped by project, with the options of one session open](docs/images/sessions.jpg)

> This is an early release and not an OpenAI product. It has been run on macOS with Codex 0.180.0.
> See [what has and has not been tested](docs/compatibility/matrix.md).

## What it does

- **Finds the real reason a session stopped.** It reads the structured error code that Codex
  stores, not the text on screen.
- **Waits for the server's verdict.** Work resumes when Codex reports that included usage is
  allowed again. A reset time that has passed is not enough.
- **Resumes the original session**, whether it is closed or still open in ChatGPT Desktop or a
  terminal. It needs no accessibility permission and never types into a window.
- **Restores native goals.** A goal stopped by an error becomes active again and keeps running turn
  after turn, across several usage windows if it has to.
- **Handles many sessions.** It lists every Codex session on the computer. You can set priorities, a
  message for each session, and a limit on how many run at once.
- **Respects your plans.** Resume only during certain hours, and keep a share of the allowance for yourself.
- **Tells you the result** with a system notification or a
  [push to your phone](docs/guides/notifications.md).
- **Keeps usage windows running**, if you turn it on. A window starts with its first use, so a very short
  message starts the next one as soon as the last one ends, and the limit resets earlier when you need it. You
  choose the hours, the model, the text and the conversation.
- **Can be operated by other agents.** A [skill](docs/guides/agent-skill.md) lets an agent you reach from your phone
  check and continue sessions.
- **Keeps the computer awake** while sessions wait or run, if you turn it on.

It leaves a session alone when you stopped it yourself, when a goal is paused or complete, or when
the cause is a spend limit, a sign-in problem, a policy block or a conversation that is too long.
It never approves commands for you, buys credits or switches accounts.

## Install

Codex must be installed and signed in. Download the file for your system from
[Releases](https://github.com/Snake-Konginchrist/codex-auto-continue/releases/latest).

| System                | File                                          |
| --------------------- | --------------------------------------------- |
| macOS (Apple silicon) | `aarch64.dmg`                                 |
| macOS (Intel)         | `x64.dmg`                                     |
| Windows               | `x64-setup.exe`                               |
| Linux                 | `amd64.deb`, `x86_64.rpm` or `amd64.AppImage` |

Only the version for Apple silicon has been opened and used so far. Please
[report](CONTRIBUTING.md) how the others work for you.

The macOS app is signed and notarized. The Windows installer is not signed yet, so Windows warns you the
first time: choose **More info**, then **Run anyway**.

The app looks for new versions and installs them when you agree. Automatic recovery stops for a moment
while it restarts.

### Build from source

You need [Rust](https://rustup.rs) 1.90 or later, Node.js 22.12 or later, [pnpm](https://pnpm.io), and the
[Tauri system packages](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/Snake-Konginchrist/codex-auto-continue.git
cd codex-auto-continue
pnpm install
pnpm bundle
```

The installers are written to `target/release/bundle`. If you only want the command line, run
`cargo build --release -p codex-auto-continue -p codex-auto-continue-daemon` and keep the two
programs in the same folder.

## Use the desktop app

Open the app and it starts the background service. Under **Interrupted**, choose **Watch** for each
session you want resumed. You can then close the window: the service keeps working.

Turn on **Start at login** in Settings to keep it running after a restart. **Watch every interrupted
session** covers the last 7 days and is off by default, because resuming uses your Codex allowance.

The app is available in English, Simplified and Traditional Chinese, Japanese, Korean, German, French and
Spanish. It follows your system. The language is the first option in Settings.

Other options are off until you choose them: the hours in which sessions may be resumed, the share of the
allowance to keep, usage windows, keeping the computer awake and the push address. **Resume now** ignores the
hours and the reserve, because you asked for it.

**Usage windows** in Settings decides when and how a new window is started:

![Settings for keeping usage windows running: hours, conversation, model and message](docs/images/settings.jpg)

## Use the command line

The desktop app includes the `codex-auto-continue` program. On macOS it is in
`/Applications/Codex Auto Continue.app/Contents/MacOS`.

```bash
codex-auto-continue start
codex-auto-continue sessions --interrupted
codex-auto-continue watch 01a2b89f-2411-73b1
codex-auto-continue status
```

| Command                                    | Purpose                                      |
| ------------------------------------------ | -------------------------------------------- |
| `start`, `stop`                            | Control the background service               |
| `status`                                   | Codex version, usage windows and reset times |
| `sessions`, `tasks`                        | List all sessions, or the ones being watched |
| `watch`, `unwatch`, `pause`, `unpause`     | Choose what is resumed                       |
| `recover <id>`                             | Check now instead of waiting                 |
| `set <id> --message <text> --priority <n>` | Options for one session                      |
| `models`                                   | Models your account can use                  |
| `log`                                      | What happened, and when                      |
| `stats`                                    | Results of the last 30 days                  |
| `test-notification`                        | Check the notification settings              |
| `config [key value]`                       | Show or change settings                      |
| `autostart enable`                         | Run at login                                 |

Session IDs can be shortened as long as they stay unique. Add `--json` for output that scripts can
read. Every setting of the app can be changed here too:

```bash
codex-auto-continue config active_hours 22:00-08:00
codex-auto-continue config reserve_percent 20
```

## Install the skill for other agents

With the skill, an agent such as Claude Code can check your Codex usage and continue interrupted sessions for you. If you
can reach that agent from your phone, you do not need to be at the computer. The agent has to run on the computer where
Codex runs.

The skill is one file. Put it where your agent looks for skills, then start a new conversation.

Claude Code, on macOS or Linux:

```bash
mkdir -p ~/.claude/skills/codex-auto-continue
curl -fsSL https://raw.githubusercontent.com/Snake-Konginchrist/codex-auto-continue/main/skills/codex-auto-continue/SKILL.md -o ~/.claude/skills/codex-auto-continue/SKILL.md
```

Codex, on macOS or Linux:

```bash
mkdir -p ~/.agents/skills/codex-auto-continue
curl -fsSL https://raw.githubusercontent.com/Snake-Konginchrist/codex-auto-continue/main/skills/codex-auto-continue/SKILL.md -o ~/.agents/skills/codex-auto-continue/SKILL.md
```

Then ask, for example, "Which Codex sessions were interrupted?" or "Continue it when usage returns". The
[guide](docs/guides/agent-skill.md) covers Windows, updates and limits.

## Goals and messages are different

| Session                          | Not open anywhere                                | Open in ChatGPT Desktop or a terminal                                  |
| -------------------------------- | ------------------------------------------------ | ---------------------------------------------------------------------- |
| Has a goal that an error stopped | The goal is reactivated and runs with no message | The goal is reactivated and one message wakes the app that has it open |
| No goal, or a goal you ended     | One message continues it for one turn            | One message is queued, and that app runs it                            |

The message is `继续` ("continue") by default. Change it with
`codex-auto-continue config resume_message "Continue"`.

## Limits you should know about

- A session that is open elsewhere is picked up within about 10 seconds. If that app does not react
  within 3 minutes, the request is withdrawn and tried again later.
- While the background service runs a session itself, you cannot open that session in Codex. It is
  released as soon as the work stops.
- Commands that need your approval are declined in sessions the service runs. Sessions open in an
  app still ask you there.
- Codex reports "stopped by the user" and "Codex crashed" in the same way. Both are left alone,
  unless the background service itself was running the session.
- Starting a usage window costs a small part of the allowance each time. By default it uses a temporary
  conversation that leaves no trace in Codex; you can choose one of your own instead. It has not been tried
  on an account with a 5-hour window yet.
- Nothing happens while the computer sleeps. The option to keep it awake does not help when you close the
  lid of a laptop.
- Message queues are an experimental Codex interface and may change.

## Privacy

Your sessions stay on your computer. There is no telemetry and no network port. The desktop app contacts
GitHub to look for new versions. If you set a push address, results and project folder names go to the service
you chose. The local database holds session titles, folders and states, never message contents. Details are
in the [security policy](SECURITY.md).

## Documentation

- [Notifications](docs/guides/notifications.md)
- [Use it from another agent](docs/guides/agent-skill.md)
- [Architecture](docs/architecture/overview.md)
- [How recovery was researched and verified](docs/research/findings.md)
- [Related projects](docs/research/related-projects.md)
- [Compatibility](docs/compatibility/matrix.md)
- [Development guide](docs/development/guide.md) and [contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

## Author

Made by 斯黄 ([Snake-Konginchrist](https://github.com/Snake-Konginchrist)), [snakekongin.com](https://snakekongin.com).
Report problems and suggest features in [Issues](https://github.com/Snake-Konginchrist/codex-auto-continue/issues).
The **About** page of the app has the same links.

## Support

The app is free. If it is useful to you, you can support its development on Ko-fi or Buy Me a Coffee, or scan the code
with WeChat.

<table align="center">
  <tr>
    <td align="center">
      <a href="https://ko-fi.com/snakekongin"><img src="https://ko-fi.com/img/githubbutton_sm.svg" width="220" alt="Support me on Ko-fi" /></a>
      <br /><br />
      <a href="https://www.buymeacoffee.com/snakekongin"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" width="220" alt="Buy Me a Coffee" /></a>
    </td>
    <td align="center">
      <img src="apps/desktop/src/features/about/wechat-reward.jpg" width="240" alt="WeChat reward code" />
    </td>
  </tr>
</table>

## Thanks

[CodexReset](https://github.com/boyso/codex-reset) inspired this project. The code here is written
independently. Other projects that helped are listed under
[related projects](docs/research/related-projects.md).

## Star history

<a href="https://www.star-history.com/?repos=Snake-Konginchrist%2Fcodex-auto-continue&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left" />
    <img alt="Star history of Codex Auto Continue" src="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left" />
  </picture>
</a>

## License

[MIT](LICENSE)
