# 参与贡献

[English](CONTRIBUTING.md)

欢迎提交问题反馈、兼容性测试结果和 Pull Request。

## 反馈问题

请在 Issue 中附上 `codex-auto-continue status` 的输出、操作系统，以及 `codex-auto-continue log` 中的相关内容。
不想公开的会话标题请先删去。

Windows、Linux 以及其他 Codex 版本的测试结果尤其有帮助。

## 改进翻译

大部分语言由 AI 翻译，需要母语者校对，方法见[翻译](docs/development/guide.zh-CN.md#翻译)。

## 提交修改

1. 除了简单的修复，请先开 Issue 讨论方案。
2. 遵循[开发指南](docs/development/guide.zh-CN.md)和 [AGENTS](AGENTS.zh-CN.md) 中的规范。
3. 补充测试。涉及恢复行为的修改，需要在 `tests/` 或 `crates/application/tests/` 中有对应的测试。
4. 运行开发指南中列出的检查。
5. 同时更新中英文文档。如果只写了一种语言，请在说明中注明，我们会协助补全。

请不要复制 `references/` 中项目的代码，应在理解思路后自行实现。

提交贡献即表示你同意以 [MIT 许可证](LICENSE)发布这些内容。
