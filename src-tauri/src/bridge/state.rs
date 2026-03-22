/**
 * [INPUT]: 依赖 session/manager 的 SessionManager, bridge/emitter 的 BatchEmitterHandle
 * [OUTPUT]: 对外提供 AppState
 * [POS]: bridge 模块的全局状态容器，Tauri managed state
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use crate::bridge::emitter::BatchEmitterHandle;
use crate::session::manager::SessionManager;

/// Tauri 全局托管状态
pub struct AppState {
    pub session_manager: SessionManager,
    pub emitter_handle: BatchEmitterHandle,
}

impl AppState {
    pub fn new(emitter_handle: BatchEmitterHandle) -> Self {
        Self {
            session_manager: SessionManager::new(),
            emitter_handle,
        }
    }
}
