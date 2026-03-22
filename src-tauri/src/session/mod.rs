/**
 * [OUTPUT]: 对外提供 session 子模块
 * [POS]: session 模块入口，会话生命周期管理（Master + Slave）
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

pub mod manager;
pub mod master_task;
pub mod slave_service;
pub mod slave_task;
pub mod types;
