/**
 * [INPUT]: 依赖 session/manager 的 SessionManager
 * [OUTPUT]: 对外提供 AppState
 * [POS]: bridge 模块的状态定义，Tauri managed state 的唯一载体
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use crate::session::manager::SessionManager;

/// 应用全局状态，由 Tauri 托管
pub struct AppState {
    pub session_manager: SessionManager,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            session_manager: SessionManager::new(),
        }
    }
}
