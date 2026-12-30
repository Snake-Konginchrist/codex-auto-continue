# 用其他 agent 操作

[English](agent-skill.md)

[`skills/codex-auto-continue`](../../skills/codex-auto-continue/SKILL.md) 是一个 skill，它教会编程 agent 通过命令行操作
Codex Auto Continue。只要有一个能从手机上使用的 agent，你不在电脑旁边时也能继续中断的 Codex 会话。

## 需要什么

- 运行 Codex 的电脑上装有 Codex Auto Continue 0.2.0 或更高版本。
- 一个能**在这台电脑上**执行命令、并支持 `SKILL.md` 格式的 agent。在云端运行的 agent 无法连接后台服务，因为它不开放任何网络端口。
- 电脑需要开机、联网并且没有睡眠。设置中的“防止电脑睡眠”在有会话等待或执行时有效，但合上笔记本的盖子后通常仍会睡眠。

不要用同一账号的 Codex 来做这件事：额度用完时，它自己也无法回答你。

## 安装

skill 只有一个文件，放到 agent 读取 skill 的位置，然后新建一个对话即可。

Claude Code，macOS 或 Linux：

```bash
mkdir -p ~/.claude/skills/codex-auto-continue
curl -fsSL https://raw.githubusercontent.com/Snake-Konginchrist/codex-auto-continue/main/skills/codex-auto-continue/SKILL.md -o ~/.claude/skills/codex-auto-continue/SKILL.md
```

Codex，macOS 或 Linux：

```bash
mkdir -p ~/.agents/skills/codex-auto-continue
curl -fsSL https://raw.githubusercontent.com/Snake-Konginchrist/codex-auto-continue/main/skills/codex-auto-continue/SKILL.md -o ~/.agents/skills/codex-auto-continue/SKILL.md
```

Windows 请在 PowerShell 中运行。下面用于 Claude Code；用于 Codex 时，把 `.claude` 换成 `.agents`：

```powershell
mkdir -Force "$HOME\.claude\skills\codex-auto-continue"
iwr https://raw.githubusercontent.com/Snake-Konginchrist/codex-auto-continue/main/skills/codex-auto-continue/SKILL.md -OutFile "$HOME\.claude\skills\codex-auto-continue\SKILL.md"
```

再次运行同样的命令即可更新 skill。

## 可以怎么说

- Codex 额度还剩多少，什么时候重置？
- 有哪些 Codex 会话中断了？
- 马上继续做登录页的那个会话。
- 等额度恢复后继续它，并让它先把测试跑完。
- 暂停那个会话。

有多个会话符合描述时，或者要继续因消费上限停下的会话时，skill 会要求 agent 先问你；除非你提出，否则不得修改设置或停止服务。
这些只是写给 agent 的要求，不是技术上的限制：能在你电脑上执行命令的 agent，可以做你能做的任何事。

## 测试情况

只读的命令已在 macOS（arm64）上用 0.2.0 版本运行过。Windows 和 Linux 的路径来自安装包的规则，没有实际试过，PowerShell 命令也没有试过。尚未在手机上通过远程 agent 试用。
