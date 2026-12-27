# Contributing

[简体中文](CONTRIBUTING.zh-CN.md)

Bug reports, compatibility results and pull requests are welcome.

## Report a problem

Open an issue with the output of `codex-auto-continue status`, your system, and the matching lines
of `codex-auto-continue log`. Remove session titles you do not want to share.

Results from Windows, from Linux and from other Codex versions are especially useful.

## Improve a translation

Most languages were translated with AI and need a native speaker to check them. See
[Translations](docs/development/guide.md#translations).

## Send a change

1. For anything larger than a fix, open an issue first so we can agree on the approach.
2. Follow the [development guide](docs/development/guide.md) and the rules in [AGENTS.md](AGENTS.md).
3. Add a test. Changes to recovery behavior need one in `tests/` or `crates/application/tests/`.
4. Run the checks listed in the development guide.
5. Update the documentation in both languages. If you only write one, say so and we will help.

Do not copy code from the projects in `references/`. Study the idea and write your own version.

By contributing you agree that your work is released under the [MIT License](LICENSE).
