# Changelog

[简体中文](CHANGELOG.zh-CN.md)

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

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
