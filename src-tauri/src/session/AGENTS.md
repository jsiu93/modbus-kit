# session/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，导出 types/manager/master_task/slave_service/slave_task
types.rs: SessionMeta/Config/Status/Handle/MasterCommand/PollDefinition/SlaveCommand/SlaveHandle/ExceptionBehavior/ExceptionRule 类型定义
manager.rs: SessionManager (RwLock<HashMap>)，会话 CRUD + Master/Slave handle 管理 + 状态/寄存器更新
master_task.rs: MasterTask 独占 Context 运行循环，三路 select! (cancel/command/poll)，FC01-04 读 + FC05/06/0F/10 写
slave_service.rs: SlaveService 实现 tokio-modbus Service trait，FC01-04 读 + FC05/06/0F/10 写响应，异常规则检查，帧日志推送
slave_task.rs: SlaveTask 运行循环，TCP/RTU 监听 + process_commands 并行 select!，管理 Slave 生命周期

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
