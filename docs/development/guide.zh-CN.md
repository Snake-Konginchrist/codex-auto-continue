# 开发指南

[English](guide.md)

## 准备环境

需要 Rust 1.90 以上、Node.js 22.12 以上、pnpm，以及 [Tauri 的系统依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
pnpm install
pnpm desktop
```

`pnpm desktop` 会构建后台服务并打开应用。如果只调整界面，可以运行 `pnpm dev`，然后在浏览器中打开
<http://localhost:1420>，此时使用的是虚构数据。

把 `CODEX_AUTO_CONTINUE_HOME` 设为临时目录，可以避免开发中的服务影响正在使用的服务。如果不希望它读取真实会话，
请同时设置 `CODEX_HOME`。

## 检查

```bash
pnpm check
```

| 检查内容                   | 命令                                               |
| -------------------------- | -------------------------------------------------- |
| 行数、循环依赖、无用代码   | `pnpm check:lines`、`check:cycles`、`check:unused` |
| 前端格式、规范、类型与测试 | `pnpm format:check`、`lint`、`typecheck`、`test`   |
| Rust 格式、规范与测试      | `cargo fmt --check`、`cargo clippy`、`cargo test`  |

Cargo 本身不允许 crate 之间循环依赖，因此只有前端需要单独检查。CI 还会用 `cargo machete` 查找无用的 Rust 依赖。

## 测试

| 位置                           | 覆盖内容                                 |
| ------------------------------ | ---------------------------------------- |
| 代码旁边                       | 小型纯函数                               |
| `crates/recovery/tests`        | 恢复策略                                 |
| `crates/notify/src`            | 推送格式，配合本地服务器                 |
| `crates/application/tests`     | 引擎，使用假客户端和由测试控制的时钟     |
| `tests/tests/recovery.rs`      | 真实的 Codex 进程，配合模拟的模型服务    |
| `apps/daemon/tests/service.rs` | 完整的后台服务，包括目标执行到一半时重启 |

后两项需要安装 Codex，否则会跳过；设置 `REQUIRE_CODEX=1` 后则视为失败。它们大约需要 30 秒，使用临时的 `CODEX_HOME`，
不消耗额度。

CI 每次都会安装最新版 Codex，因此即使本仓库没有改动，也可能因 Codex 更新而失败。日志中会显示所用的版本。

GitHub 的 macOS 机器不足，任务排队约 15 分钟后会被取消，整次运行随之失败。`rerun-lost-jobs.yml` 会在 10 分钟后重新运行这类任务，
最多 6 次。只要有任务确实失败，它就不做任何处理，因此不会掩盖错误。

## 翻译

文案位于 `apps/desktop/src/i18n/locales`，每种语言一个 JSON 文件，采用 [i18next](https://www.i18next.com) 的格式。
以英文为准：写错键名会导致类型检查失败，遗漏文案、复数形式或占位符会由测试发现。

如需新增语言，请复制 `en.json` 并翻译，然后在同一目录上一级的 `languages.ts` 和 `index.ts` 中登记。

通知由后台服务显示，其文案位于 `crates/notify/messages.json`，新增语言时也需要在那里添加。

项目自身维护英文和简体中文。其他语言由 AI 翻译，尚未经过母语者校对，欢迎指正。

## 运行时文件

后台服务的设置（`config.toml`）、数据库、日志和套接字都在同一个目录中：

- macOS：`~/Library/Application Support/codex-auto-continue`
- Linux：`~/.local/share/codex-auto-continue`
- Windows：`%LOCALAPPDATA%\codex-auto-continue\data`

设置 `RUST_LOG=debug` 可以在 `daemon.log` 中得到更详细的日志。

## 发布

1. 更新 `Cargo.toml` 中的版本号，并在中英文更新日志中添加带有版本号和日期的小节。
2. 推送到 `main`，等待 CI 通过。
3. 为同一个提交推送 `v0.2.0` 形式的标签。如果版本号不一致，或该提交的 CI 没有通过，发布流程会直接停止。
   随后构建安装包，其中两种 macOS 版本在同一台机器上完成。所有系统都成功后，才会创建一个草稿，说明取自更新日志。
4. 测试安装包，然后发布草稿。

如需为同一标签重新运行，请先删除已有的草稿。在分支上手动运行该流程只会构建安装包，不会创建发布。

已安装的应用从最新的公开发布中读取 `latest.json`，因此草稿公开后才会发现新版本。

发布流程需要以下仓库密钥：

| 密钥                                                              | 用途                          |
| ----------------------------------------------------------------- | ----------------------------- |
| `TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 为更新签名                    |
| `APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD`                 | Developer ID Application 证书 |
| `APPLE_API_ISSUER`、`APPLE_API_KEY`、`APPLE_API_KEY_P8`           | 公证                          |

用于校验更新的公钥位于 `tauri.conf.json`。如果私钥丢失，已安装的应用将无法再更新。本地构建不需要这些密钥，只会使用
ad hoc 签名，也不生成更新文件。Windows 安装包没有签名。
