/**
 * [OUTPUT]: 对外提供 AppError, Result
 * [POS]: core 模块的统一错误类型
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
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Connection(msg) => write!(f, "连接错误: {msg}"),
            AppError::Protocol(msg) => write!(f, "协议错误: {msg}"),
            AppError::Serial(msg) => write!(f, "串口错误: {msg}"),
            AppError::SessionNotFound(id) => write!(f, "会话不存在: {id}"),
            AppError::Io(msg) => write!(f, "IO 错误: {msg}"),
            AppError::Project(msg) => write!(f, "项目错误: {msg}"),
        }
    }
}

impl std::error::Error for AppError {}

pub type Result<T> = std::result::Result<T, AppError>;
