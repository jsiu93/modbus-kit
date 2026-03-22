/**
 * [INPUT]: 依赖 tokio_modbus::client::tcp, session/types 的 TcpConfig
 * [OUTPUT]: 对外提供 connect() 异步函数
 * [POS]: transport 模块的 TCP 连接实现
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::net::SocketAddr;
use tokio_modbus::client::tcp;
use tokio_modbus::slave::Slave;

use crate::core::error::{AppError, Result};
use crate::session::types::TcpConfig;

/// 建立 Modbus TCP 连接
pub async fn connect(config: &TcpConfig) -> Result<tokio_modbus::client::Context> {
    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .map_err(|e| AppError::Connection(format!("地址解析失败: {e}")))?;

    tcp::connect_slave(addr, Slave(config.unit_id))
        .await
        .map_err(|e| AppError::Connection(format!("TCP 连接失败: {e}")))
}
