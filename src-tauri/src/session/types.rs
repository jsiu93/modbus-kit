/**
 * [INPUT]: 依赖 core/protocol, core/register 的类型定义
 * [OUTPUT]: 对外提供 SessionId, TransportType, SessionRole, SessionConfig, SessionStatus, SessionMeta
 * [POS]: session 模块的类型定义层，描述会话的所有维度
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use serde::{Deserialize, Serialize};

use crate::core::register::{ByteOrder, DisplayFormat};

/// 会话 ID（UUID 字符串）
pub type SessionId = String;

/// 传输类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportType {
    Tcp,
    Rtu,
}

/// 会话角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionRole {
    Master,
    Slave,
}

/// TCP 连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TcpConfig {
    pub host: String,
    pub port: u16,
    pub unit_id: u8,
    pub timeout_ms: u64,
}

/// RTU 连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RtuConfig {
    pub port_name: String,
    pub baud_rate: u32,
    pub data_bits: u8,
    pub stop_bits: u8,
    pub parity: String,
    pub unit_id: u8,
    pub timeout_ms: u64,
}

/// 会话连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "transport")]
pub enum SessionConfig {
    Tcp(TcpConfig),
    Rtu(RtuConfig),
}

/// 轮询定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PollDefinition {
    pub function_code: u8,
    pub start_address: u16,
    pub quantity: u16,
    pub interval_ms: u64,
}

/// 会话运行状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionStatus {
    Idle,
    Connecting,
    Connected,
    Polling,
    Disconnected,
    Error,
}

/// 会话元数据（传给前端的轻量摘要）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMeta {
    pub id: SessionId,
    pub name: String,
    pub role: SessionRole,
    pub transport: TransportType,
    pub status: SessionStatus,
    pub display_format: DisplayFormat,
    pub byte_order: ByteOrder,
}

/// 创建会话的请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSessionRequest {
    pub name: String,
    pub role: SessionRole,
    pub config: SessionConfig,
}
