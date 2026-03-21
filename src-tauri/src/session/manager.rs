/**
 * [INPUT]: 依赖 session/types 的 SessionId, SessionMeta, CreateSessionRequest
 * [INPUT]: 依赖 core/register 的 RegisterBank, DisplayFormat, ByteOrder
 * [OUTPUT]: 对外提供 SessionManager
 * [POS]: session 模块的核心容器，管理所有会话的创建/查询/销毁
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::HashMap;
use std::sync::RwLock;

use crate::core::register::{ByteOrder, DisplayFormat, RegisterBank};
use crate::session::types::*;

/// 单个会话的内部状态
struct SessionInner {
    meta: SessionMeta,
    config: SessionConfig,
    register_bank: RegisterBank,
}

/// 会话管理器 — 所有会话的容器
pub struct SessionManager {
    sessions: RwLock<HashMap<SessionId, SessionInner>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// 创建新会话
    pub fn create_session(&self, req: CreateSessionRequest) -> SessionMeta {
        let id = uuid::Uuid::new_v4().to_string();
        let transport = match &req.config {
            SessionConfig::Tcp(_) => TransportType::Tcp,
            SessionConfig::Rtu(_) => TransportType::Rtu,
        };

        let meta = SessionMeta {
            id: id.clone(),
            name: req.name,
            role: req.role,
            transport,
            status: SessionStatus::Idle,
            display_format: DisplayFormat::Hex,
            byte_order: ByteOrder::BigEndian,
        };

        let inner = SessionInner {
            meta: meta.clone(),
            config: req.config,
            register_bank: RegisterBank::default(),
        };

        self.sessions.write().unwrap().insert(id, inner);
        meta
    }

    /// 获取所有会话元数据
    pub fn list_sessions(&self) -> Vec<SessionMeta> {
        self.sessions
            .read()
            .unwrap()
            .values()
            .map(|s| s.meta.clone())
            .collect()
    }

    /// 获取单个会话元数据
    pub fn get_session(&self, id: &str) -> Option<SessionMeta> {
        self.sessions.read().unwrap().get(id).map(|s| s.meta.clone())
    }

    /// 删除会话
    pub fn remove_session(&self, id: &str) -> bool {
        self.sessions.write().unwrap().remove(id).is_some()
    }

    /// 获取会话的寄存器快照
    pub fn get_registers(&self, id: &str) -> Option<RegisterBank> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .map(|s| s.register_bank.clone())
    }

    /// 获取会话配置
    #[allow(dead_code)]
    pub fn get_config(&self, id: &str) -> Option<SessionConfig> {
        self.sessions.read().unwrap().get(id).map(|s| s.config.clone())
    }
}
