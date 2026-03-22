/**
 * [OUTPUT]: 对外提供 core 子模块的所有公开类型
 * [POS]: core 模块入口，纯 Modbus 逻辑层，零 Tauri 依赖
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

pub mod error;
pub mod format;
pub mod frame;
pub mod protocol;
pub mod register;
