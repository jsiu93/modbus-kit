# polling/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，re-export PollScheduler
scheduler.rs: PollScheduler 调度器，PollSlot 时间片管理，指数退避（2^n × base, 上限 10x），next_due() async 无活跃时永久挂起

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
