/**
 * [OUTPUT]: 对外提供 FrameDirection, RawFrame
 * [POS]: core 模块的原始帧日志结构，记录收发的每一帧字节
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 帧方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameDirection {
    Tx,
    Rx,
}

/// 原始帧日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawFrame {
    /// 全局递增序列号
    pub seq: u64,
    /// 所属会话 ID
    pub session_id: String,
    /// 收发方向
    pub direction: FrameDirection,
    /// 时间戳
    pub timestamp: DateTime<Utc>,
    /// 原始字节（十六进制字符串）
    pub hex_data: String,
    /// 解析摘要（可选，如 "FC03 addr=0 qty=10"）
    pub summary: Option<String>,
    /// 是否异常（CRC 错误、超时、异常响应等）
    pub is_error: bool,
    /// 错误描述
    pub error_msg: Option<String>,
}
