# Changelog

[简体中文](CHANGELOG.zh-CN.md)

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Desktop app and tray menu in Traditional Chinese, Japanese, Korean, German, French and Spanish.
- The background service switches to the new Codex after an update, without a restart.

### Changed

- Translations use i18next, with one JSON file per language.

## [0.1.0] - 2026-12-28

First public version.

### Added

- Detection of interrupted sessions from the structured error codes of Codex.
- Recovery after usage limits, rate limits, network failures and server errors.
- Native goal recovery, kept separate from sending a message.
- Recovery of sessions that are open in another Codex, through its message queue.
- Background service with priorities, a concurrency limit, backoff and recovery after a restart.
- Command line client and desktop app in English and Simplified Chinese.
- Start at login on macOS, Linux and Windows.
