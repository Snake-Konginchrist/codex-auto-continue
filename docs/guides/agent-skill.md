# Use it from another agent

[简体中文](agent-skill.zh-CN.md)

The skill in [`skills/codex-auto-continue`](../../skills/codex-auto-continue/SKILL.md) teaches a coding agent to
operate Codex Auto Continue through its command line. With an agent that you can reach from your phone, you can
continue an interrupted Codex session while you are away from the computer.

## What you need

- Codex Auto Continue 0.2.0 or later on the computer where Codex runs.
- An agent that can run commands **on that computer** and supports the `SKILL.md` format. An agent that runs in the
  cloud cannot reach the service: it opens no network port.
- The computer has to be on, awake and online. **Keep the computer awake** in Settings helps while sessions wait or
  run, but not when you close the lid of a laptop.

Do not use Codex itself for this with the same account: when its usage is exhausted, it cannot answer you either.

## Install

Copy the folder to where your agent looks for skills, then start a new conversation:

```bash
git clone --depth 1 https://github.com/Snake-Konginchrist/codex-auto-continue.git
mkdir -p ~/.claude/skills ~/.agents/skills
cp -R codex-auto-continue/skills/codex-auto-continue ~/.claude/skills/
cp -R codex-auto-continue/skills/codex-auto-continue ~/.agents/skills/
```

Claude Code reads `~/.claude/skills`, and Codex reads `~/.agents/skills`. On Windows these folders are in
`%USERPROFILE%`. Copy the folder again after an update.

## What you can say

- How much Codex usage is left, and when does it reset?
- Which Codex sessions were interrupted?
- Continue the one about the login page now.
- Continue it when usage returns, and tell it to finish the tests first.
- Pause that session.

The skill makes the agent ask when several sessions match, and before it continues a session that stopped at a spend
limit. It is told not to change settings or stop the service unless you ask. These are instructions to the agent, not
technical barriers: an agent that can run commands on your computer can do everything you can.

## What was tested

The commands that only read were run on macOS (arm64) with version 0.2.0. The paths for Windows and Linux come from the installers and
were not tried. No remote agent on a phone has been tried yet.
