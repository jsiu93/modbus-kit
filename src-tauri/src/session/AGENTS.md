# session/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，导出 types/manager/master_task
types.rs: SessionMeta/Config/Status/Handle/MasterCommand/PollDefinition 类型定义
manager.rs: SessionManager (RwLock<HashMap>)，会话 CRUD + handle 管理 + 状态/寄存器更新
master_task.rs: MasterTask 独占 Context 运行循环，三路 select! (cancel/command/poll)，FC01-04 读 + FC05/06/0F/10 写

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
