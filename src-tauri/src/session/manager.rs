/**
 * [INPUT]: 依赖 session/types 的 SessionId, SessionMeta, CreateSessionRequest, SessionHandle, SlaveHandle, SessionStatus
 * [INPUT]: 依赖 core/register 的 RegisterBank, DisplayFormat, ByteOrder, DataArea
 * [OUTPUT]: 对外提供 SessionManager
 * [POS]: session 模块的核心容器，管理所有会话的创建/查询/销毁/连接生命周期（Master + Slave）
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::core::register::{ByteOrder, DataArea, DisplayFormat, RegisterBank};
use crate::session::types::*;

/// 单个会话的内部状态
struct SessionInner {
    meta: SessionMeta,
    config: SessionConfig,
    register_bank: RegisterBank,
    handle: Option<SessionHandle>,
    slave_handle: Option<SlaveHandle>,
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
            handle: None,
            slave_handle: None,
        };

        self.sessions.write().unwrap().insert(id, inner);
        meta
    }

    pub fn list_sessions(&self) -> Vec<SessionMeta> {
        self.sessions
            .read()
            .unwrap()
            .values()
            .map(|s| s.meta.clone())
            .collect()
    }

    pub fn get_session(&self, id: &str) -> Option<SessionMeta> {
        self.sessions.read().unwrap().get(id).map(|s| s.meta.clone())
    }

    /// 删除会话（若有运行中的 Master/Slave Task 则先取消）
    pub fn remove_session(&self, id: &str) -> bool {
        if let Some(inner) = self.sessions.write().unwrap().remove(id) {
            if let Some(handle) = inner.handle {
                handle.cancel_token.cancel();
            }
            if let Some(slave) = inner.slave_handle {
                slave.cancel_token.cancel();
            }
            true
        } else {
            false
        }
    }

    pub fn get_registers(&self, id: &str) -> Option<RegisterBank> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .map(|s| s.register_bank.clone())
    }

    pub fn get_config(&self, id: &str) -> Option<SessionConfig> {
        self.sessions.read().unwrap().get(id).map(|s| s.config.clone())
    }

    /// 更新会话状态
    pub fn set_status(&self, id: &str, status: SessionStatus) {
        if let Some(inner) = self.sessions.write().unwrap().get_mut(id) {
            inner.meta.status = status;
        }
    }

    /// 存入 MasterTask handle
    pub fn set_handle(&self, id: &str, handle: SessionHandle) {
        if let Some(inner) = self.sessions.write().unwrap().get_mut(id) {
            inner.handle = Some(handle);
        }
    }

    /// 取出 handle（断开连接时使用，取出后 inner.handle 为 None）
    pub fn take_handle(&self, id: &str) -> Option<SessionHandle> {
        self.sessions.write().unwrap().get_mut(id).and_then(|inner| inner.handle.take())
    }

    /// 更新寄存器快照
    pub fn update_registers(&self, id: &str, bank: RegisterBank) {
        if let Some(inner) = self.sessions.write().unwrap().get_mut(id) {
            inner.register_bank = bank;
        }
    }

    /// 更新连接配置
    pub fn update_config(&self, id: &str, config: SessionConfig) {
        if let Some(inner) = self.sessions.write().unwrap().get_mut(id) {
            inner.config = config;
        }
    }

    /// 更新显示格式
    pub fn update_display(&self, id: &str, format: DisplayFormat, byte_order: ByteOrder) -> Option<SessionMeta> {
        let mut sessions = self.sessions.write().unwrap();
        if let Some(inner) = sessions.get_mut(id) {
            inner.meta.display_format = format;
            inner.meta.byte_order = byte_order;
            Some(inner.meta.clone())
        } else {
            None
        }
    }

    /// 判断会话是否有运行中的 handle
    pub fn has_handle(&self, id: &str) -> bool {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .map_or(false, |s| s.handle.is_some())
    }

    /// 获取 MasterTask 命令发送器的 clone（用于跨 await 发送命令）
    pub fn get_command_tx(&self, id: &str) -> Option<tokio::sync::mpsc::Sender<MasterCommand>> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .and_then(|s| s.handle.as_ref())
            .map(|h| h.command_tx.clone())
    }

    // ── Slave Handle 管理 ──

    pub fn set_slave_handle(&self, id: &str, handle: SlaveHandle) {
        if let Some(inner) = self.sessions.write().unwrap().get_mut(id) {
            inner.slave_handle = Some(handle);
        }
    }

    pub fn take_slave_handle(&self, id: &str) -> Option<SlaveHandle> {
        self.sessions.write().unwrap().get_mut(id).and_then(|inner| inner.slave_handle.take())
    }

    pub fn has_slave_handle(&self, id: &str) -> bool {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .map_or(false, |s| s.slave_handle.is_some())
    }

    /// 获取 Slave 共享寄存器引用
    pub fn get_slave_register_bank(&self, id: &str) -> Option<Arc<RwLock<RegisterBank>>> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .and_then(|s| s.slave_handle.as_ref())
            .map(|h| h.register_bank.clone())
    }

    /// 获取 Slave 异常规则引用
    pub fn get_slave_exception_rules(&self, id: &str) -> Option<Arc<RwLock<ExceptionRuleMap>>> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .and_then(|s| s.slave_handle.as_ref())
            .map(|h| h.exception_rules.clone())
    }

    /// 获取 SlaveTask 命令发送器
    pub fn get_slave_command_tx(&self, id: &str) -> Option<tokio::sync::mpsc::Sender<SlaveCommand>> {
        self.sessions
            .read()
            .unwrap()
            .get(id)
            .and_then(|s| s.slave_handle.as_ref())
            .map(|h| h.command_tx.clone())
    }
}
