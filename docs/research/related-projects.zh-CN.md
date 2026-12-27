# 相关项目

[English](related-projects.md)

调研时间为 2026 年 12 月，方式是阅读文档和源码。没有运行其中任何程序，也没有复制代码。Commit 与许可证见
[references/README.zh-CN.md](../../references/README.zh-CN.md)。

| 项目                                                                                                        | 恢复方式                                                         | 对本项目的启发                                   |
| ----------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------ |
| [openai/codex](https://github.com/openai/codex)                                                             | 官方源码                                                         | 错误码、目标状态、会话锁与消息队列               |
| [boyso/codex-reset](https://github.com/boyso/codex-reset)                                                   | app-server，或向桌面端模拟键盘输入                               | 把额度与中断的会话放在一起展示                   |
| [songyb111-gachon/codex-auto-resume-windows](https://github.com/songyb111-gachon/codex-auto-resume-windows) | 官方队列，适用于已打开的会话                                     | 不重试原因不明的失败，避免重复发送消息           |
| [progressrdx/codex-auto-resume](https://github.com/progressrdx/codex-auto-resume)                           | 桌面端的内部消息，每次处理一个指定任务                           | 依赖内部消息并不可靠：桌面端更新后移除了这些消息 |
| [wd-moo/codex-quota-resume](https://github.com/wd-moo/codex-quota-resume)                                   | 读取会话日志，再向窗口输入                                       | 应确认任务真的继续了，而不是假设消息已送达       |
| [qxd-ljy/codex-goal-auto-retry-build](https://github.com/qxd-ljy/codex-goal-auto-retry-build)               | 修改 Codex，使目标在出错后保持激活                               | 目标变为受阻的过程；该方案中额度耗尽仍会停止     |
| [lutzkind/codex-auto-resume](https://github.com/lutzkind/codex-auto-resume)                                 | 到重置时间后执行 `codex exec resume`，已于 2026 年 11 月停止维护 | 终端仍打开会话时会失败，因此需要两条通道         |

列表中的 `Lay-quq/codex-auto-runner` 已无法访问。

## 本项目的不同之处

- 通过两条通道，同时支持已关闭和已打开的会话。
- 会重新激活目标，而不只是发送消息。
- 面向 macOS、Linux 和 Windows 编写，后台服务不依赖窗口。
