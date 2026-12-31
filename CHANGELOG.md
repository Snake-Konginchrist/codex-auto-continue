# Changelog

[简体中文](CHANGELOG.zh-CN.md)

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.3.1] - 2027-01-01

### Added

- A WeChat reward code on the About page.

### Fixed

- The Ko-fi link on the About page opened an old address.
- **Resume now** refused a session that no error had interrupted, but still added it to the watched sessions.

## [0.3.0] - 2026-12-30

### Added

- More options for keeping usage windows running: the hours in which it may send, the model of the temporary
  conversation, and the text of the message. The model falls back to the Codex default when your account can no
  longer use it.
- `codex-auto-continue models` lists the models your account can use.
- A [skill](https://github.com/Snake-Konginchrist/codex-auto-continue/blob/main/docs/guides/agent-skill.md) that teaches
  other agents to check and continue sessions, for example from your phone.
- Links to support the author, on the About page and in the README.

### Changed

- Settings now says that keeping usage windows running needs automatic recovery to be on.

### Fixed

- On macOS, a second icon appeared in the Dock after an in-app update. The version you update from does the restart, so
  you may see it once more when you update to 0.3.0.

## [0.2.0] - 2026-12-28

### Added

- Keep usage windows running: when a 5-hour or 7-day window has not started, a very short message starts it,
  so the limit resets earlier. Off by default because it uses a little of your allowance. The message goes to
  a temporary conversation, or to one you choose.
- System notifications when a session has finished, needs your attention, or could not be resumed.
- [Push messages](https://github.com/Snake-Konginchrist/codex-auto-continue/blob/main/docs/guides/notifications.md)
  to your phone or chat through Bark, Feishu, WeCom, DingTalk, Telegram, Slack, Discord, Teams, ntfy and
  other services. Session titles and contents are never sent.
- Resume only during the hours you choose.
- Keep a share of your allowance: no session is resumed automatically below it.
- Keep the computer awake while sessions wait or run.
- Priority and message for each session in the desktop app.
- Results of the last 30 days in the desktop app and with `codex-auto-continue stats`.
- An About page with the author, the source code, and where to report problems.

### Changed

- The language is now the first option in Settings.
- A system notification tells you about a new version, even when the window is closed.
- The setting `discovery_limit` is gone. Old settings files that contain it still work.

### Fixed

- After you switched Codex accounts, usage and waiting times of the old account were still shown.
- Only the 100 most recent sessions were listed. Now all of them are.

## [0.1.0] - 2026-12-28

First public version.

### Added

- Detection of interrupted sessions from the structured error codes of Codex.
- Recovery after usage limits, rate limits, network failures and server errors.
- Native goal recovery, kept separate from sending a message.
- Recovery of sessions that are open in another Codex, through its message queue.
- Background service with priorities, a concurrency limit, backoff and recovery after a restart.
- When Codex is updated, the background service switches to the new version without a restart.
- Command line client in English.
- Desktop app in English, Simplified and Traditional Chinese, Japanese, Korean, German, French and
  Spanish.
- Windows installer in the same eight languages, with a choice of folder.
- Signed updates from within the desktop app.
- Start at login on macOS, Linux and Windows.
