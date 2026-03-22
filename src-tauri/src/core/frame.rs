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

impl RawFrame {
    /// 构造发送帧（读请求）
    pub fn new_tx(session_id: &str, seq: u64, fc: u8, addr: u16, qty: u16) -> Self {
        let hex_data = format!(
            "{:02X} {:04X} {:04X}",
            fc, addr, qty
        );
        let summary = Some(format!("FC{:02X} addr={} qty={}", fc, addr, qty));

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data,
            summary,
            is_error: false,
            error_msg: None,
        }
    }

    /// 构造发送帧（写请求）
    pub fn new_tx_write(
        session_id: &str,
        seq: u64,
        fc: u8,
        addr: u16,
        data_hex: &str,
    ) -> Self {
        let hex_data = format!("{:02X} {:04X} {}", fc, addr, data_hex);
        let summary = Some(format!("FC{:02X} addr={} write", fc, addr));

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data,
            summary,
            is_error: false,
            error_msg: None,
        }
    }

    /// 构造接收帧（读响应，寄存器数据）
    pub fn new_rx_registers(
        session_id: &str,
        seq: u64,
        fc: u8,
        values: &[u16],
    ) -> Self {
        let byte_count = values.len() * 2;
        let data_hex: String = values
            .iter()
            .map(|v| format!("{:04X}", v))
            .collect::<Vec<_>>()
            .join(" ");
        let hex_data = format!("{:02X} {:02X} {}", fc, byte_count, data_hex);
        let summary = Some(format!("FC{:02X} {} registers", fc, values.len()));

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data,
            summary,
            is_error: false,
            error_msg: None,
        }
    }

    /// 构造接收帧（读响应，线圈数据）
    pub fn new_rx_coils(
        session_id: &str,
        seq: u64,
        fc: u8,
        values: &[bool],
    ) -> Self {
        // 线圈按位打包
        let byte_count = (values.len() + 7) / 8;
        let mut bytes = vec![0u8; byte_count];
        for (i, &v) in values.iter().enumerate() {
            if v {
                bytes[i / 8] |= 1 << (i % 8);
            }
        }
        let data_hex: String = bytes.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
        let hex_data = format!("{:02X} {:02X} {}", fc, byte_count, data_hex);
        let summary = Some(format!("FC{:02X} {} coils", fc, values.len()));

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data,
            summary,
            is_error: false,
            error_msg: None,
        }
    }

    /// 构造写响应帧（回显确认）
    pub fn new_rx_write_ack(session_id: &str, seq: u64, fc: u8, addr: u16) -> Self {
        let hex_data = format!("{:02X} {:04X} OK", fc, addr);
        let summary = Some(format!("FC{:02X} addr={} 写入成功", fc, addr));

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data,
            summary,
            is_error: false,
            error_msg: None,
        }
    }

    /// 构造错误帧
    pub fn new_error(session_id: &str, seq: u64, fc: u8, error: &str) -> Self {
        let hex_data = format!("{:02X} ERR", fc);

        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data,
            summary: None,
            is_error: true,
            error_msg: Some(error.to_string()),
        }
    }

    // ── Slave 视角帧（RX=收到Master请求，TX=发出响应） ──

    /// Slave 收到 Master 读请求
    pub fn new_slave_rx(session_id: &str, seq: u64, fc: u8, addr: u16, qty: u16) -> Self {
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} {:04X} {:04X}", fc, addr, qty),
            summary: Some(format!("FC{:02X} addr={} qty={}", fc, addr, qty)),
            is_error: false,
            error_msg: None,
        }
    }

    /// Slave 收到 Master 写请求
    pub fn new_slave_rx_write(session_id: &str, seq: u64, fc: u8, addr: u16, data_hex: &str) -> Self {
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Rx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} {:04X} {}", fc, addr, data_hex),
            summary: Some(format!("FC{:02X} addr={} write", fc, addr)),
            is_error: false,
            error_msg: None,
        }
    }

    /// Slave 发出寄存器响应
    pub fn new_slave_tx_registers(session_id: &str, seq: u64, fc: u8, values: &[u16]) -> Self {
        let byte_count = values.len() * 2;
        let data_hex: String = values.iter().map(|v| format!("{:04X}", v)).collect::<Vec<_>>().join(" ");
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} {:02X} {}", fc, byte_count, data_hex),
            summary: Some(format!("FC{:02X} {} registers", fc, values.len())),
            is_error: false,
            error_msg: None,
        }
    }

    /// Slave 发出线圈响应
    pub fn new_slave_tx_coils(session_id: &str, seq: u64, fc: u8, values: &[bool]) -> Self {
        let byte_count = (values.len() + 7) / 8;
        let mut bytes = vec![0u8; byte_count];
        for (i, &v) in values.iter().enumerate() {
            if v { bytes[i / 8] |= 1 << (i % 8); }
        }
        let data_hex: String = bytes.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} {:02X} {}", fc, byte_count, data_hex),
            summary: Some(format!("FC{:02X} {} coils", fc, values.len())),
            is_error: false,
            error_msg: None,
        }
    }

    /// Slave 发出写确认
    pub fn new_slave_tx_write_ack(session_id: &str, seq: u64, fc: u8, addr: u16) -> Self {
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} {:04X} OK", fc, addr),
            summary: Some(format!("FC{:02X} addr={} 写入确认", fc, addr)),
            is_error: false,
            error_msg: None,
        }
    }

    /// Slave 发出异常响应
    pub fn new_slave_tx_exception(session_id: &str, seq: u64, fc: u8, exception: &str) -> Self {
        Self {
            seq,
            session_id: session_id.to_string(),
            direction: FrameDirection::Tx,
            timestamp: Utc::now(),
            hex_data: format!("{:02X} EXCEPTION", fc | 0x80),
            summary: Some(format!("FC{:02X} 异常: {}", fc, exception)),
            is_error: true,
            error_msg: Some(exception.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tx_frame_hex() {
        let f = RawFrame::new_tx("s1", 1, 0x03, 0, 10);
        assert_eq!(f.hex_data, "03 0000 000A");
        assert_eq!(f.summary.unwrap(), "FC03 addr=0 qty=10");
        assert!(!f.is_error);
    }

    #[test]
    fn test_rx_registers_frame() {
        let f = RawFrame::new_rx_registers("s1", 2, 0x03, &[0x0001, 0x0002]);
        assert_eq!(f.hex_data, "03 04 0001 0002");
        assert_eq!(f.summary.unwrap(), "FC03 2 registers");
    }

    #[test]
    fn test_rx_coils_frame() {
        // 10 个线圈: true, false, true, false, false, false, false, false, true, true
        let coils = vec![true, false, true, false, false, false, false, false, true, true];
        let f = RawFrame::new_rx_coils("s1", 3, 0x01, &coils);
        // byte 0: bit0=1, bit2=1 = 0x05; byte 1: bit0=1, bit1=1 = 0x03
        assert_eq!(f.hex_data, "01 02 05 03");
    }

    #[test]
    fn test_error_frame() {
        let f = RawFrame::new_error("s1", 4, 0x03, "连接超时");
        assert!(f.is_error);
        assert_eq!(f.error_msg.unwrap(), "连接超时");
    }
}
