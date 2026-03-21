/**
 * [OUTPUT]: 对外提供 FunctionCode, ExceptionCode, ModbusRequest, ModbusResponse, ResponseData
 * [POS]: core 模块的协议定义层，所有 Modbus PDU 结构的唯一真相源
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use serde::{Deserialize, Serialize};

/// Modbus 功能码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionCode {
    ReadCoils = 0x01,
    ReadDiscreteInputs = 0x02,
    ReadHoldingRegisters = 0x03,
    ReadInputRegisters = 0x04,
    WriteSingleCoil = 0x05,
    WriteSingleRegister = 0x06,
    WriteMultipleCoils = 0x0F,
    WriteMultipleRegisters = 0x10,
}

/// Modbus 异常码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExceptionCode {
    IllegalFunction = 0x01,
    IllegalDataAddress = 0x02,
    IllegalDataValue = 0x03,
    SlaveDeviceFailure = 0x04,
    Acknowledge = 0x05,
    SlaveDeviceBusy = 0x06,
}

/// Modbus 请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusRequest {
    pub unit_id: u8,
    pub function: FunctionCode,
    pub address: u16,
    pub quantity: u16,
    pub data: Option<Vec<u16>>,
}

/// Modbus 响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ResponseData {
    Registers { values: Vec<u16> },
    Coils { values: Vec<bool> },
    Exception { code: ExceptionCode },
}

/// Modbus 响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusResponse {
    pub unit_id: u8,
    pub function: FunctionCode,
    pub data: ResponseData,
}
