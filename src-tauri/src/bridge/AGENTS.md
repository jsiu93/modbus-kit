# bridge/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，导出 commands/state/emitter
commands.rs: 16 个 Tauri command（CRUD 6 + 连接管理 2 + 轮询 2 + 写操作 4 + 配置 2），mpsc Sender clone 避免跨 await 持锁
state.rs: AppState 结构体，持有 SessionManager + BatchEmitterHandle
emitter.rs: BatchEmitter 150ms flush，帧/寄存器/状态三类事件聚合，50K 帧 ring buffer

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
