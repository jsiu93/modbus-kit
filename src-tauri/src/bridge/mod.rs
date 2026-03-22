/**
 * [OUTPUT]: 对外提供 bridge 子模块
 * [POS]: bridge 模块入口，Tauri 胶水层
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

pub mod commands;
pub mod emitter;
pub mod state;
