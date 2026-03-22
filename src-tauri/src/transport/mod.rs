/**
 * [OUTPUT]: 对外提供 tcp, rtu 子模块
 * [POS]: transport 模块入口，统一 TCP 和 RTU 的连接建立
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

pub mod rtu;
pub mod tcp;
