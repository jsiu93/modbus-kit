/**
 * [INPUT]: 依赖 core/protocol, core/register 的类型定义
 * [OUTPUT]: 对外提供 SessionId, TransportType, SessionRole, SessionConfig, SessionStatus, SessionMeta,
 *           MasterCommand, SessionHandle, SlaveCommand, SlaveHandle, ExceptionBehavior, ExceptionRule, PollDefinition
 * [POS]: session 模块的类型定义层，描述会话的所有维度（Master + Slave）
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::core::register::{ByteOrder, DataArea, DisplayFormat, RegisterBank};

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
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

/// 会话运行状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionStatus {
    Idle,
    Connecting,
    Connected,
    Polling,
    Listening,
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

/// MasterTask 的控制命令
#[derive(Debug)]
pub enum MasterCommand {
    StartPolling(Vec<PollDefinition>),
    StopPolling,
    WriteSingleCoil { address: u16, value: bool },
    WriteSingleRegister { address: u16, value: u16 },
    WriteMultipleCoils { address: u16, values: Vec<bool> },
    WriteMultipleRegisters { address: u16, values: Vec<u16> },
    Disconnect,
}

/// MasterTask 的运行时 handle，存储在 SessionManager 中
pub struct SessionHandle {
    pub command_tx: mpsc::Sender<MasterCommand>,
    pub cancel_token: CancellationToken,
}

// ── Slave 类型 ──

/// 异常行为模拟
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExceptionBehavior {
    Normal,
    IllegalFunction,
    IllegalDataAddress,
    IllegalDataValue,
    Timeout { ms: u64 },
}

/// 异常规则（序列化友好版本，用于前端展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExceptionRule {
    pub area: DataArea,
    pub address: u16,
    pub behavior: ExceptionBehavior,
}

/// 异常规则键
pub type ExceptionRuleMap = HashMap<(DataArea, u16), ExceptionBehavior>;

/// SlaveTask 的控制命令
#[derive(Debug)]
pub enum SlaveCommand {
    SetRegister { area: DataArea, address: u16, value: u16 },
    SetCoil { area: DataArea, address: u16, value: bool },
    SetRegisters { area: DataArea, address: u16, values: Vec<u16> },
    SetCoils { area: DataArea, address: u16, values: Vec<bool> },
    SetExceptionRule { area: DataArea, address: u16, behavior: ExceptionBehavior },
    ClearExceptionRules,
    Stop,
}

/// SlaveTask 的运行时 handle，共享寄存器和异常规则
pub struct SlaveHandle {
    pub command_tx: mpsc::Sender<SlaveCommand>,
    pub cancel_token: CancellationToken,
    pub register_bank: Arc<RwLock<RegisterBank>>,
    pub exception_rules: Arc<RwLock<ExceptionRuleMap>>,
}
