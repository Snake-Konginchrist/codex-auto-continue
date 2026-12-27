# 更新日志

[English](CHANGELOG.md)

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循[语义化版本](https://semver.org/lang/zh-CN/)。

## [0.1.0] - 2026-12-28

首个公开版本。

### 新增

- 根据 Codex 的结构化错误码检测中断的会话。
- 在额度耗尽、限流、网络故障和服务端错误之后自动恢复。
- 恢复原生目标，并与发送普通消息明确区分。
- 通过消息队列恢复正在其他 Codex 中打开的会话。
- 后台服务支持优先级、并发上限、退避重试，以及重启后接着执行。
- 命令行客户端，以及支持中英文的桌面端。
- 在 macOS、Linux 和 Windows 上登录时启动。
