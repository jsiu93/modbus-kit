/**
 * [INPUT]: 依赖 tokio_modbus::client::rtu, tokio_serial, session/types 的 RtuConfig
 * [OUTPUT]: 对外提供 connect() 异步函数
 * [POS]: transport 模块的 RTU 串口连接实现
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use tokio_modbus::client::rtu;
use tokio_modbus::slave::Slave;
use tokio_serial::SerialStream;

use crate::core::error::{AppError, Result};
use crate::session::types::RtuConfig;

/// 建立 Modbus RTU 串口连接
pub async fn connect(config: &RtuConfig) -> Result<tokio_modbus::client::Context> {
    let builder = tokio_serial::new(&config.port_name, config.baud_rate)
        .data_bits(to_data_bits(config.data_bits))
        .stop_bits(to_stop_bits(config.stop_bits))
        .parity(to_parity(&config.parity));

    let stream = SerialStream::open(&builder)
        .map_err(|e| AppError::Serial(format!("串口打开失败: {e}")))?;

    Ok(rtu::attach_slave(stream, Slave(config.unit_id)))
}

fn to_data_bits(bits: u8) -> tokio_serial::DataBits {
    match bits {
        7 => tokio_serial::DataBits::Seven,
        _ => tokio_serial::DataBits::Eight,
    }
}

fn to_stop_bits(bits: u8) -> tokio_serial::StopBits {
    match bits {
        2 => tokio_serial::StopBits::Two,
        _ => tokio_serial::StopBits::One,
    }
}

fn to_parity(parity: &str) -> tokio_serial::Parity {
    match parity {
        "Even" => tokio_serial::Parity::Even,
        "Odd" => tokio_serial::Parity::Odd,
        _ => tokio_serial::Parity::None,
    }
}
