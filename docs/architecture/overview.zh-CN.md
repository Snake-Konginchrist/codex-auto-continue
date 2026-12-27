# 架构

[English](overview.md)

所有业务逻辑都在一个后台服务中，桌面端和命令行只是它的客户端。

```mermaid
flowchart LR
    GUI[桌面端] -->|本地 IPC| D
    CLI[命令行] -->|本地 IPC| D
    subgraph D[后台服务]
        E[引擎] --> P[恢复策略]
        E --> S[(SQLite)]
        E --> A[Codex 适配器]
    end
    A -->|读取状态、投递消息| M[监视用 app-server]
    A -->|执行已关闭的会话| O[每个会话一个 app-server]
    M -.->|Codex 共享数据库| X[ChatGPT 桌面端或终端]
```

## 一次调度

引擎每 30 秒调度一次，用户操作后也会立即调度。

1. **监视。** 列出最近的会话，读取其中有变化的部分。因可恢复原因中断的会话会得到下次检查的时间。
2. **跟踪。** 检查正在恢复的会话。只有观察到新的一轮执行，并且它正常结束，才算恢复成功。
3. **派发。** 对已到时间的会话查询额度，重新读取会话状态，有空闲名额时发起恢复。

## 任务状态

```mermaid
stateDiagram-v2
    [*] --> watching
    watching --> waiting_quota: 额度耗尽
    watching --> waiting_retry: 网络或服务端故障
    waiting_retry --> waiting_quota: 期间额度也耗尽
    waiting_quota --> resuming: 额度可用
    waiting_retry --> resuming: 退避结束
    resuming --> running: 观察到新的一轮
    resuming --> waiting_retry: 对方没有响应
    running --> watching: 执行完成
    running --> waiting_quota: 再次耗尽额度
    watching --> needs_attention: 原因不可自动恢复
    waiting_retry --> needs_attention: 尝试次数过多
    needs_attention --> watching: 用户处理或有新进展
```

任何状态都可以变为 `paused`。具体规则见 `crates/domain/src/task_state.rs`。

## 两条通道

Codex 通过锁保证同一时间只有一个进程写入某个会话。

- **自有通道。** 会话没有被打开。后台服务为它单独启动一个 app-server，执行停止后立即退出，从而马上释放锁。
- **交接通道。** 会话正由其他进程打开。后台服务先更新目标（如果有），再把消息放入 Codex 自己的队列，由打开会话的进程执行。

适配器优先尝试自有通道。如果某个会话可以读取，Codex 却拒绝加载，则改用交接通道。

## 并发约定

只有调度循环会发起恢复，用户命令则可以随时修改任务。等待 Codex 期间不持有任何锁；写回之前会确认任务自读取以来没有变化，
否则放弃本次更新，因此始终以用户的操作为准。

每个请求都带有由失败的那一轮和尝试次数组成的标识。如果队列中已有相同标识的消息，就不会重复添加。

## 与最初方案的差异

- **只有一个 Codex 适配器，而不是两个。** 命令行与桌面端共用数据和协议，真正有影响的是会话由哪个进程打开，而不是由谁创建。
- **调度与监视是 `application` 的模块。** 如果拆成独立的 crate，它们仍需共享全部状态。

## 接入其他 Agent

在 `crates/adapters` 下新建 crate，实现 `crates/domain/src/port.rs` 中的 `AgentClient`，把错误映射为 `FailureCategory`，
再到 `apps/daemon` 中组装。此外，引擎还需要能够识别会话属于哪个 Agent，这部分目前尚未实现。
