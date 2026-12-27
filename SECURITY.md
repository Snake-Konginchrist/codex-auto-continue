# Security policy

[简体中文](SECURITY.zh-CN.md)

## Report a vulnerability

Please use [private vulnerability reporting](https://github.com/Snake-Konginchrist/codex-auto-continue/security/advisories/new)
instead of a public issue. Include the version, the system and the steps to reproduce.

Only the latest release receives fixes.

## How the project protects you

- **Local only.** The service opens no network port. Programs talk to it through a Unix socket or a
  Windows named pipe that only your user account can open.
- **Updates are verified.** The desktop app gets updates from GitHub Releases, and installs them only if
  they carry the signature of this project and you agree.
- **Your sign-in stays with Codex.** This project never reads or stores Codex credentials. Every
  request goes through the Codex program you installed.
- **No approvals on your behalf.** When the service runs a session, requests for approval are
  declined. Your model, sandbox and approval settings are left as they are.
- **No message contents on disk.** The database stores session titles, folders and states. Codex
  uses the start of the first message as a title when a session has no name, so a title can contain
  that text.
- **Failures it does not recognize are not retried.**

Anything that already runs as your user can also use the service, just as it can run Codex directly.
