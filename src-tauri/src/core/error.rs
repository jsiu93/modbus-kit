/**
 * [OUTPUT]: 对外提供 AppError, Result
 * [POS]: core 模块的统一错误类型，所有业务错误的唯一归口
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppError {
    /// 连接失败
    Connection(String),
    /// 协议错误
    Protocol(String),
    /// 串口错误
    Serial(String),
    /// 会话不存在
    SessionNotFound(String),
    /// IO 错误
    Io(String),
    /// 项目文件错误
    Project(String),
    /// 超时
    Timeout(String),
    /// 轮询错误
    Polling(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(msg) => write!(f, "连接错误: {msg}"),
            Self::Protocol(msg) => write!(f, "协议错误: {msg}"),
            Self::Serial(msg) => write!(f, "串口错误: {msg}"),
            Self::SessionNotFound(id) => write!(f, "会话不存在: {id}"),
            Self::Io(msg) => write!(f, "IO 错误: {msg}"),
            Self::Project(msg) => write!(f, "项目错误: {msg}"),
            Self::Timeout(msg) => write!(f, "超时: {msg}"),
            Self::Polling(msg) => write!(f, "轮询错误: {msg}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
