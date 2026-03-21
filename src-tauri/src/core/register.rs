/**
 * [OUTPUT]: 对外提供 DataArea, DisplayFormat, ByteOrder, RegisterBank
 * [POS]: core 模块的寄存器存储层，四区寄存器的统一抽象
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use serde::{Deserialize, Serialize};

/// 数据区类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataArea {
    Coils,
    DiscreteInputs,
    HoldingRegisters,
    InputRegisters,
}

/// 显示格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayFormat {
    U16,
    I16,
    U32,
    I32,
    F32,
    F64,
    Hex,
    Binary,
    Ascii,
}

/// 字节序
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ByteOrder {
    BigEndian,
    LittleEndian,
    WordSwap,
    ByteSwap,
}

/// 寄存器银行 — 四区统一存储
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterBank {
    pub coils: Vec<bool>,
    pub discrete_inputs: Vec<bool>,
    pub holding_registers: Vec<u16>,
    pub input_registers: Vec<u16>,
}

impl Default for RegisterBank {
    fn default() -> Self {
        Self::new(100, 100, 100, 100)
    }
}

impl RegisterBank {
    pub fn new(
        coil_count: usize,
        di_count: usize,
        hr_count: usize,
        ir_count: usize,
    ) -> Self {
        Self {
            coils: vec![false; coil_count],
            discrete_inputs: vec![false; di_count],
            holding_registers: vec![0u16; hr_count],
            input_registers: vec![0u16; ir_count],
        }
    }
}
