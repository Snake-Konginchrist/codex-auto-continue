# 项目规范

[English](AGENTS.md)

适用于所有修改本仓库的人和 AI 编程工具。

## 技术栈

- 核心：Rust（edition 2024）、Tokio、SQLite（通过 SQLx）、Clap、Serde、tracing
- 桌面端：Tauri 2、React、严格模式的 TypeScript、Vite、Tailwind CSS、shadcn/ui 约定、Zustand、i18next
- 工程：Cargo workspace、pnpm workspace、GitHub Actions

在 `typescript-eslint` 支持更新的版本之前，TypeScript 保持在 6.0。

## 目录与职责

| 路径                             | 职责                                         | 允许依赖              |
| -------------------------------- | -------------------------------------------- | --------------------- |
| `crates/domain`                  | 领域模型、任务状态机、端口，不做输入输出     | 无内部依赖            |
| `crates/recovery`                | 纯策略：分类、选择方式、计算时间             | domain                |
| `crates/application`             | 用例：监视、跟踪、派发、用户命令             | domain、recovery      |
| `crates/storage`                 | SQLite 仓库                                  | domain                |
| `crates/config`                  | 配置文件                                     | domain                |
| `crates/ipc`                     | 本地协议、服务端与客户端                     | domain                |
| `crates/platform`                | 路径、程序查找、开机自启、系统通知、防止睡眠 | 无内部依赖            |
| `crates/notify`                  | 系统通知与推送                               | domain、platform      |
| `crates/adapters/codex`          | Codex app-server 协议                        | domain                |
| `apps/daemon`                    | 组装全部模块，是唯一持有业务逻辑的进程       | 全部 crate            |
| `apps/cli`                       | 命令行客户端                                 | domain、ipc、platform |
| `apps/desktop`                   | 桌面客户端                                   | ipc、platform         |
| `packages/shared`、`packages/ui` | 前端共享的类型、工具与组件                   | 不得依赖 `apps`       |
| `tests`                          | 使用真实 Codex 的集成测试                    | adapter、domain       |
| `skills`                         | 教其他 agent 使用命令行的 skill              | 不依赖内部模块        |

## 设计原则

1. 每个模块只有一项职责，高内聚、低耦合，禁止循环依赖。
2. 业务逻辑只依赖 `crates/domain/src/port.rs` 中的接口，不依赖具体实现。
3. 系统差异只能出现在 `crates/platform`，IPC 的差异只能出现在 `endpoint.rs`。
4. Codex 的细节只能出现在 `crates/adapters/codex`。使用结构化错误码，不要匹配错误文本。
5. 不在业务逻辑中写死路径、客户端版本、额度周期或续跑消息。
6. 不为尚不存在的功能创建空 crate 或抽象。
7. 桌面端只能通过 `apps/desktop/src/api` 使用 Tauri。
8. 每项功能都必须同时支持 macOS、Windows 和 Linux，没有试用过的部分要在兼容性文档中如实说明。
9. 推送格式以各服务的官方文档为准，并在 `docs/guides/notifications.zh-CN.md` 中附上链接。没有官方文档的服务不要添加。

## 不得意外改变的行为

- 绝不恢复用户主动停止的会话，也不恢复原因不明的失败。
- 绝不代替用户批准任何操作。
- 以 `ordinaryUsageAllowed` 为准；有该字段时，不得根据百分比或重置时间推断额度已恢复。
- 在代码、日志和界面中始终区分“恢复原生目标”与“发送消息”。
- 恢复前必须重新读取会话，若已有新的进展则放弃。
- 绝不记录对话内容，也绝不把会话标题或内容发送给推送服务。

## 代码规范

- **每个手写源文件不超过 300 行**，包括空行和注释，建议 100 至 200 行。按职责拆分，不得靠压缩代码规避，由
  `pnpm check:lines` 检查。
- **注释使用简体中文，命名使用英文。** 每个模块和公开接口都要有文档注释，说明设计原因、边界条件和并发约定，不要逐行翻译代码。
- 后台服务与命令行的输出使用英文。通知是例外，其文案位于 `crates/notify/messages.json`，包含应用支持的全部语言。桌面端使用 i18next，每种语言对应
  `apps/desktop/src/i18n/locales` 中的一个 JSON 文件。不要在组件中直接书写界面文字，修改时必须同时更新所有语言，测试会检查遗漏。
- 测试以外禁止使用 `unwrap`、`expect` 和 `panic`，前端禁止使用 `any`，可恢复的错误要有明确的类型。

## 参考项目

第三方源码放在 `references/`，除 README 外都被 Git 忽略。使用 `--depth 1` 克隆，在 `references/README.md` 中记录地址、
许可证、Commit 和参考价值。不运行其中的脚本，不作为依赖，不复制代码。

## 文档

默认使用英文，每份文档都有以 `.zh-CN.md` 结尾的中文版本，两者需要同时更新。没有测试过的内容必须如实说明。

功能有变化时，在同一次修改中更新文档。界面有变化时，还需要重新截取 `docs/images` 中的中英文截图，
并且只使用 `pnpm dev` 显示的演示数据。

## 提交前检查

```bash
pnpm check
```

该命令会执行 CI 中的检查，但不含查找无用 Rust 依赖的 `cargo machete`。集成测试需要安装 Codex，使用临时的 `CODEX_HOME` 和本地模拟的模型服务，不消耗额度。
详见[开发指南](docs/development/guide.zh-CN.md)。
