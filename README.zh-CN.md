# Codex Auto Continue

[English](README.md)

[![CI](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml/badge.svg)](https://github.com/Snake-Konginchrist/codex-auto-continue/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

额度用完、网络中断或服务端出错时，Codex 会停下来。Codex Auto Continue 会等到可以继续时，自动恢复原来的
会话。它同时支持 Codex CLI 和 ChatGPT 桌面端中的 Codex，还能让停下的 `/goal` 重新进入自主执行状态。

![按项目分组的中断会话，并显示下次检查的倒计时](docs/images/sessions.jpg)

> 这是早期版本，也不是 OpenAI 的产品。目前已在 macOS 与 Codex 0.180.0 上实际运行，
> 详见[哪些已经测试、哪些还没有](docs/compatibility/matrix.zh-CN.md)。

## 功能

- **找到真正的中断原因。** 读取 Codex 保存的结构化错误码，而不是识别屏幕上的文字。
- **以服务端的结论为准。** 只有 Codex 明确表示套餐额度可用时才恢复，仅仅过了重置时间还不够。
- **恢复原来的会话。** 会话已关闭，或仍在桌面端、终端中打开，都可以恢复。不需要辅助功能权限，也不会模拟键盘输入。
- **恢复原生目标。** 因错误停下的目标会重新激活，一轮接一轮地执行，必要时可以跨越多个额度周期。
- **统一管理多个会话。** 支持优先级，并限制同时执行的数量。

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

界面支持英语、简体中文、繁体中文、日语、韩语、德语、法语和西班牙语，默认跟随系统，也可以在设置中切换。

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
| `sessions`、`tasks`                        | 列出最近的会话，或正在监视的会话    |
| `watch`、`unwatch`、`pause`、`unpause`     | 选择要恢复哪些会话                  |
| `recover <id>`                             | 立即检查，不再等待                  |
| `set <id> --message <文本> --priority <n>` | 单独设置某个会话                    |
| `log`                                      | 查看发生过什么                      |
| `config [名称 值]`                         | 查看或修改设置                      |
| `autostart enable`                         | 登录时启动                          |

会话 ID 只要不重复就可以简写。加上 `--json` 可以得到便于脚本处理的输出。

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
- 消息队列属于 Codex 的实验性接口，将来可能变化。

## 隐私

会话数据都保存在你的电脑上，没有遥测，也不监听网络端口。桌面端会访问 GitHub 以检查新版本。本地数据库只保存会话标题、目录和状态，不保存对话内容。
详见[安全策略](SECURITY.zh-CN.md)。

## 文档

- [架构](docs/architecture/overview.zh-CN.md)
- [恢复机制的调研与验证](docs/research/findings.zh-CN.md)
- [相关项目](docs/research/related-projects.zh-CN.md)
- [兼容性](docs/compatibility/matrix.zh-CN.md)
- [开发指南](docs/development/guide.zh-CN.md)与[参与贡献](CONTRIBUTING.zh-CN.md)
- [更新日志](CHANGELOG.zh-CN.md)

## 致谢

本项目的灵感来自 [CodexReset](https://github.com/boyso/codex-reset)，代码为独立编写。其他提供过帮助的项目列在
[相关项目](docs/research/related-projects.zh-CN.md)中。

## 许可证

[MIT](LICENSE)
