# Codex Auto Continue

[English](README.md)

[![CI](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml/badge.svg)](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

额度用完、网络中断或服务端出错时，Codex 会停下来。Codex Auto Continue 会等到可以继续时，自动恢复原来的
会话。它同时支持 Codex CLI 和 ChatGPT 桌面端中的 Codex，还能让停下的 `/goal` 重新进入自主执行状态。

![按项目分组的中断会话，其中一个展开了单独的选项](docs/images/sessions.zh-CN.jpg)

> 这是早期版本，也不是 OpenAI 的产品。目前已在 macOS 与 Codex 0.180.0 上实际运行，
> 详见[哪些已经测试、哪些还没有](docs/compatibility/matrix.zh-CN.md)。

## 功能

- **找到真正的中断原因。** 读取 Codex 保存的结构化错误码，而不是识别屏幕上的文字。
- **以服务端的结论为准。** 只有 Codex 明确表示套餐额度可用时才恢复，仅仅过了重置时间还不够。
- **恢复原来的会话。** 会话已关闭，或仍在桌面端、终端中打开，都可以恢复。不需要辅助功能权限，也不会模拟键盘输入。
- **恢复原生目标。** 因错误停下的目标会重新激活，一轮接一轮地执行，必要时可以跨越多个额度周期。
- **统一管理多个会话。** 列出电脑上的全部 Codex 会话，可以分别设置优先级和续跑消息，并限制同时执行的数量。
- **配合你的安排。** 可以只在指定时间段内恢复，也可以为自己保留一部分额度。
- **主动告诉你结果。** 显示系统通知，或[推送到手机](docs/guides/notifications.zh-CN.md)。
- **保持额度窗口计时**（需要开启）。窗口从第一次使用时才开始计时，因此上一个窗口结束后，会立即用一条极短的消息开启下一个，
  等你真正需要时能更早重置。时间段、模型、消息内容和所用的对话都可以自己选择。
- **可以由其他 agent 操作。** 通过 [skill](docs/guides/agent-skill.zh-CN.md)，你能从手机上让 agent 查看并继续会话。
- **防止电脑睡眠**（需要开启）。只在有会话等待恢复或正在执行时生效。

以下情况不会自动恢复：你自己停止的会话，已暂停或已完成的目标，以及达到消费上限、登录失效、被策略拦截或对话过长。
它也不会代替你批准命令、购买额度或切换账号。

## 安装

请先确认 Codex 已安装并登录，然后从
[Releases](https://github.com/Snake-Konginchrist/codex-auto-continue/releases/latest) 下载对应系统的文件。

| 系统                | 文件                                          |
| ------------------- | --------------------------------------------- |
| macOS（Apple 芯片） | `aarch64.dmg`                                 |
| macOS（Intel）      | `x64.dmg`                                     |
| Windows             | `x64-setup.exe`                               |
| Linux               | `amd64.deb`、`x86_64.rpm` 或 `amd64.AppImage` |

目前只有 Apple 芯片版本实际打开并使用过，欢迎[反馈](CONTRIBUTING.zh-CN.md)其他版本的情况。

macOS 版本已签名并经过公证。Windows 安装包尚未签名，首次运行时系统会发出警告：点击**更多信息**，再点击**仍要运行**。

应用会自动检查新版本，并在你同意后安装。重新启动期间，自动恢复会短暂停止。

### 从源码构建

需要 [Rust](https://rustup.rs) 1.90 以上、Node.js 22.12 以上、[pnpm](https://pnpm.io)，以及
[Tauri 的系统依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
git clone https://github.com/Snake-Konginchrist/codex-auto-continue.git
cd codex-auto-continue
pnpm install
pnpm bundle
```

安装包位于 `target/release/bundle`。如果只需要命令行，请运行
`cargo build --release -p codex-auto-continue -p codex-auto-continue-daemon`，并把两个程序放在同一个目录。

## 使用桌面端

打开应用后，后台服务会自动启动。在**已中断**中，为需要恢复的会话点击**监视**即可。之后可以关闭窗口，后台服务会继续工作。

如果希望重启电脑后仍然有效，请在设置中开启**登录时启动**。**监视所有中断的会话**只包括最近 7 天的会话，并且默认关闭，因为恢复会消耗你的 Codex 额度。

界面支持英语、简体中文、繁体中文、日语、韩语、德语、法语和西班牙语，默认跟随系统，也可以在设置的第一项中切换。

其他选项默认关闭，由你自行开启：允许恢复的时间段、保留的额度比例、保持额度窗口、防止睡眠和推送地址。
**立即恢复**是你的明确要求，因此不受时间段和额度保留的限制。

设置中的**额度窗口**决定何时、以何种方式开启新的窗口：

![保持额度窗口的设置：时间段、对话、模型与消息内容](docs/images/settings.zh-CN.jpg)

## 使用命令行

桌面端已包含 `codex-auto-continue` 程序，在 macOS 上位于
`/Applications/Codex Auto Continue.app/Contents/MacOS`。

```bash
codex-auto-continue start
codex-auto-continue sessions --interrupted
codex-auto-continue watch 01a2b89f-2411-73b1
codex-auto-continue status
```

| 命令                                       | 用途                                |
| ------------------------------------------ | ----------------------------------- |
| `start`、`stop`                            | 启动或停止后台服务                  |
| `status`                                   | 查看 Codex 版本、额度窗口与重置时间 |
| `sessions`、`tasks`                        | 列出全部会话，或正在监视的会话      |
| `watch`、`unwatch`、`pause`、`unpause`     | 选择要恢复哪些会话                  |
| `recover <id>`                             | 立即检查，不再等待                  |
| `set <id> --message <文本> --priority <n>` | 单独设置某个会话                    |
| `models`                                   | 查看当前账号可以使用的模型          |
| `log`                                      | 查看发生过什么                      |
| `stats`                                    | 查看最近 30 天的恢复结果            |
| `test-notification`                        | 检查通知设置                        |
| `config [名称 值]`                         | 查看或修改设置                      |
| `autostart enable`                         | 登录时启动                          |

会话 ID 只要不重复就可以简写。加上 `--json` 可以得到便于脚本处理的输出。应用中的所有设置也都可以在这里修改：

```bash
codex-auto-continue config active_hours 22:00-08:00
codex-auto-continue config reserve_percent 20
```

## 为其他 agent 安装 skill

装上 skill 后，Claude Code 等 agent 可以替你查看 Codex 额度，并继续中断的会话。如果你能从手机上使用这个 agent，就不必守在电脑旁。
agent 需要运行在使用 Codex 的那台电脑上。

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

之后就可以直接说“有哪些 Codex 会话中断了？”或“等额度恢复后继续它”。Windows 的安装方法、如何更新以及使用限制见
[详细说明](docs/guides/agent-skill.zh-CN.md)。

## 恢复目标与发送消息的区别

| 会话                       | 没有在别处打开                     | 正在桌面端或终端中打开                     |
| -------------------------- | ---------------------------------- | ------------------------------------------ |
| 有因错误停下的目标         | 重新激活目标并自主执行，不发送消息 | 重新激活目标，再用一条消息唤醒打开它的程序 |
| 没有目标，或目标已由你结束 | 发送一条消息，继续执行一轮         | 消息进入队列，由打开它的程序执行           |

默认消息是“继续”，可以用 `codex-auto-continue config resume_message "请接着完成"` 修改。

## 使用前需要了解的限制

- 在别处打开的会话，对方大约在 10 秒内开始执行。如果 3 分钟内没有反应，请求会被撤回，稍后重试。
- 后台服务自己执行某个会话时，你无法在 Codex 中打开它。执行一停下就会立即释放。
- 由后台服务执行的会话中，需要你批准的命令会被拒绝；在应用中打开的会话仍会在那里询问你。
- Codex 对“用户主动停止”和“Codex 崩溃”的记录完全相同，因此两者都不会自动恢复，除非该会话当时由后台服务执行。
- 每次开启额度窗口都会消耗少量额度。默认使用临时对话，不会在 Codex 中留下记录，也可以指定你自己的某个对话。
  该功能尚未在有 5 小时窗口的账号上试用过。
- 电脑睡眠期间不会执行任何操作。即使开启了防止睡眠，合上笔记本的盖子后通常仍会睡眠。
- 消息队列属于 Codex 的实验性接口，将来可能变化。

## 隐私

会话数据都保存在你的电脑上，没有遥测，也不监听网络端口。桌面端会访问 GitHub 以检查新版本。如果设置了推送地址，
恢复结果和项目文件夹名称会发送给你选择的服务。本地数据库只保存会话标题、目录和状态，不保存对话内容。
详见[安全策略](SECURITY.zh-CN.md)。

## 文档

- [通知](docs/guides/notifications.zh-CN.md)
- [用其他 agent 操作](docs/guides/agent-skill.zh-CN.md)
- [架构](docs/architecture/overview.zh-CN.md)
- [恢复机制的调研与验证](docs/research/findings.zh-CN.md)
- [相关项目](docs/research/related-projects.zh-CN.md)
- [兼容性](docs/compatibility/matrix.zh-CN.md)
- [开发指南](docs/development/guide.zh-CN.md)与[参与贡献](CONTRIBUTING.zh-CN.md)
- [更新日志](CHANGELOG.zh-CN.md)

## 作者

斯黄（[Snake-Konginchrist](https://github.com/Snake-Konginchrist)），个人网站 [snakekongin.com](https://snakekongin.com)。
问题和建议请提交到 [Issues](https://github.com/Snake-Konginchrist/codex-auto-continue/issues)，应用的**关于**页中也有这些链接。

## 赞赏

本应用免费使用。如果它对你有帮助，欢迎通过 Ko-fi 或 Buy Me a Coffee 支持后续开发，也可以用微信扫一扫赞赏码。

<table align="center">
  <tr>
    <td align="center">
      <a href="https://ko-fi.com/snakekongin"><img src="https://ko-fi.com/img/githubbutton_sm.svg" width="220" alt="通过 Ko-fi 赞赏" /></a>
      <br /><br />
      <a href="https://www.buymeacoffee.com/snakekongin"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" width="220" alt="通过 Buy Me a Coffee 赞赏" /></a>
    </td>
    <td align="center">
      <img src="apps/desktop/src/features/about/wechat-reward.jpg" width="240" alt="微信赞赏码" />
    </td>
  </tr>
</table>

## 致谢

本项目的灵感来自 [CodexReset](https://github.com/boyso/codex-reset)，代码为独立编写。其他提供过帮助的项目列在
[相关项目](docs/research/related-projects.zh-CN.md)中。

## 星标历史

<a href="https://www.star-history.com/?repos=Snake-Konginchrist%2Fcodex-auto-continue&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left" />
    <img alt="Codex Auto Continue 的星标历史" src="https://api.star-history.com/chart?repos=Snake-Konginchrist/codex-auto-continue&type=date&legend=top-left" />
  </picture>
</a>

## 许可证

[MIT](LICENSE)
