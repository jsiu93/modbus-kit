/**
 * [INPUT]: 依赖 tokio_modbus::server::Service, core/frame, core/register, bridge/emitter, session/types
 * [OUTPUT]: 对外提供 SlaveService
 * [POS]: session 模块的 Slave 请求处理器，实现 tokio-modbus Service trait，响应 Master 的读写请求
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::HashMap;
use std::future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use tokio_modbus::prelude::*;
use tokio_modbus::server::Service;

use crate::bridge::emitter::BatchEmitterHandle;
use crate::core::frame::RawFrame;
use crate::core::register::{DataArea, RegisterBank};
use crate::session::types::{ExceptionBehavior, ExceptionRuleMap, SessionId};

/// 全局帧序号（与 master_task 共享原子计数器）
static SLAVE_FRAME_SEQ: AtomicU64 = AtomicU64::new(1_000_000);

fn next_seq() -> u64 {
    SLAVE_FRAME_SEQ.fetch_add(1, Ordering::Relaxed)
}

/// Slave 服务 — 处理来自 Master 的 Modbus 请求
#[derive(Clone)]
pub struct SlaveService {
    session_id: SessionId,
    register_bank: Arc<RwLock<RegisterBank>>,
    exception_rules: Arc<RwLock<ExceptionRuleMap>>,
    emitter: BatchEmitterHandle,
}

impl SlaveService {
    pub fn new(
        session_id: SessionId,
        register_bank: Arc<RwLock<RegisterBank>>,
        exception_rules: Arc<RwLock<ExceptionRuleMap>>,
        emitter: BatchEmitterHandle,
    ) -> Self {
        Self { session_id, register_bank, exception_rules, emitter }
    }

    /// 检查异常规则，命中则返回对应异常码
    fn check_exception(&self, area: DataArea, addr: u16) -> Option<ExceptionBehavior> {
        let rules = self.exception_rules.read().unwrap();
        rules.get(&(area, addr)).cloned()
    }

    /// 校验地址范围
    fn validate_range(&self, addr: u16, qty: u16, len: usize) -> Result<(), Exception> {
        let end = addr as usize + qty as usize;
        if end > len {
            return Err(Exception::IllegalDataAddress);
        }
        Ok(())
    }

    /// 将 ExceptionBehavior 映射为 Modbus Exception（Timeout 返回 None 表示不响应）
    fn behavior_to_result(&self, behavior: &ExceptionBehavior, fc: u8) -> Result<(), Option<Exception>> {
        match behavior {
            ExceptionBehavior::Normal => Ok(()),
            ExceptionBehavior::IllegalFunction => {
                self.emit_exception(fc, "IllegalFunction");
                Err(Some(Exception::IllegalFunction))
            }
            ExceptionBehavior::IllegalDataAddress => {
                self.emit_exception(fc, "IllegalDataAddress");
                Err(Some(Exception::IllegalDataAddress))
            }
            ExceptionBehavior::IllegalDataValue => {
                self.emit_exception(fc, "IllegalDataValue");
                Err(Some(Exception::IllegalDataValue))
            }
            ExceptionBehavior::Timeout { .. } => {
                self.emit_exception(fc, "Timeout(无响应)");
                // 返回 None 表示不发送响应，Master 侧超时
                Err(None)
            }
        }
    }

    fn emit_exception(&self, fc: u8, msg: &str) {
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_exception(&self.session_id, next_seq(), fc, msg),
        );
    }

    /// 核心请求处理
    fn handle_request(&self, req: Request<'static>) -> Result<Option<Response>, Exception> {
        match req {
            Request::ReadCoils(addr, qty) => self.read_coils(addr, qty, DataArea::Coils, 0x01),
            Request::ReadDiscreteInputs(addr, qty) => self.read_coils(addr, qty, DataArea::DiscreteInputs, 0x02),
            Request::ReadHoldingRegisters(addr, qty) => self.read_registers(addr, qty, DataArea::HoldingRegisters, 0x03),
            Request::ReadInputRegisters(addr, qty) => self.read_registers(addr, qty, DataArea::InputRegisters, 0x04),
            Request::WriteSingleCoil(addr, value) => self.write_single_coil(addr, value),
            Request::WriteSingleRegister(addr, value) => self.write_single_register(addr, value),
            Request::WriteMultipleCoils(addr, values) => self.write_multiple_coils(addr, &values),
            Request::WriteMultipleRegisters(addr, values) => self.write_multiple_registers(addr, &values),
            _ => {
                self.emit_exception(0x00, "IllegalFunction");
                Err(Exception::IllegalFunction)
            }
        }
    }

    fn read_coils(&self, addr: u16, qty: u16, area: DataArea, fc: u8) -> Result<Option<Response>, Exception> {
        // 记录收到的请求
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx(&self.session_id, next_seq(), fc, addr, qty),
        );

        // 检查异常规则
        if let Some(behavior) = self.check_exception(area, addr) {
            match self.behavior_to_result(&behavior, fc) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None), // Timeout: 不响应
            }
        }

        let bank = self.register_bank.read().unwrap();
        let source = match area {
            DataArea::Coils => &bank.coils,
            DataArea::DiscreteInputs => &bank.discrete_inputs,
            _ => unreachable!(),
        };
        self.validate_range(addr, qty, source.len())?;

        let values: Vec<bool> = source[addr as usize..(addr + qty) as usize].to_vec();

        // 记录响应帧
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_coils(&self.session_id, next_seq(), fc, &values),
        );

        let resp = match area {
            DataArea::Coils => Response::ReadCoils(values),
            DataArea::DiscreteInputs => Response::ReadDiscreteInputs(values),
            _ => unreachable!(),
        };
        Ok(Some(resp))
    }

    fn read_registers(&self, addr: u16, qty: u16, area: DataArea, fc: u8) -> Result<Option<Response>, Exception> {
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx(&self.session_id, next_seq(), fc, addr, qty),
        );

        if let Some(behavior) = self.check_exception(area, addr) {
            match self.behavior_to_result(&behavior, fc) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None),
            }
        }

        let bank = self.register_bank.read().unwrap();
        let source = match area {
            DataArea::HoldingRegisters => &bank.holding_registers,
            DataArea::InputRegisters => &bank.input_registers,
            _ => unreachable!(),
        };
        self.validate_range(addr, qty, source.len())?;

        let values: Vec<u16> = source[addr as usize..(addr + qty) as usize].to_vec();

        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_registers(&self.session_id, next_seq(), fc, &values),
        );

        let resp = match area {
            DataArea::HoldingRegisters => Response::ReadHoldingRegisters(values),
            DataArea::InputRegisters => Response::ReadInputRegisters(values),
            _ => unreachable!(),
        };
        Ok(Some(resp))
    }

    fn write_single_coil(&self, addr: u16, value: bool) -> Result<Option<Response>, Exception> {
        let data_hex = if value { "FF00" } else { "0000" };
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx_write(&self.session_id, next_seq(), 0x05, addr, data_hex),
        );

        if let Some(behavior) = self.check_exception(DataArea::Coils, addr) {
            match self.behavior_to_result(&behavior, 0x05) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None),
            }
        }

        let mut bank = self.register_bank.write().unwrap();
        if addr as usize >= bank.coils.len() {
            return Err(Exception::IllegalDataAddress);
        }
        bank.coils[addr as usize] = value;
        let bank_snapshot = bank.clone();
        drop(bank);

        self.emitter.push_registers(&self.session_id, bank_snapshot);
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_write_ack(&self.session_id, next_seq(), 0x05, addr),
        );
        Ok(Some(Response::WriteSingleCoil(addr, value)))
    }

    fn write_single_register(&self, addr: u16, value: u16) -> Result<Option<Response>, Exception> {
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx_write(&self.session_id, next_seq(), 0x06, addr, &format!("{:04X}", value)),
        );

        if let Some(behavior) = self.check_exception(DataArea::HoldingRegisters, addr) {
            match self.behavior_to_result(&behavior, 0x06) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None),
            }
        }

        let mut bank = self.register_bank.write().unwrap();
        if addr as usize >= bank.holding_registers.len() {
            return Err(Exception::IllegalDataAddress);
        }
        bank.holding_registers[addr as usize] = value;
        let bank_snapshot = bank.clone();
        drop(bank);

        self.emitter.push_registers(&self.session_id, bank_snapshot);
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_write_ack(&self.session_id, next_seq(), 0x06, addr),
        );
        Ok(Some(Response::WriteSingleRegister(addr, value)))
    }

    fn write_multiple_coils(&self, addr: u16, values: &[bool]) -> Result<Option<Response>, Exception> {
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx_write(&self.session_id, next_seq(), 0x0F, addr, &format!("qty={}", values.len())),
        );

        if let Some(behavior) = self.check_exception(DataArea::Coils, addr) {
            match self.behavior_to_result(&behavior, 0x0F) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None),
            }
        }

        let mut bank = self.register_bank.write().unwrap();
        let end = addr as usize + values.len();
        if end > bank.coils.len() {
            return Err(Exception::IllegalDataAddress);
        }
        for (i, &v) in values.iter().enumerate() {
            bank.coils[addr as usize + i] = v;
        }
        let bank_snapshot = bank.clone();
        drop(bank);

        self.emitter.push_registers(&self.session_id, bank_snapshot);
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_write_ack(&self.session_id, next_seq(), 0x0F, addr),
        );
        Ok(Some(Response::WriteMultipleCoils(addr, values.len() as u16)))
    }

    fn write_multiple_registers(&self, addr: u16, values: &[u16]) -> Result<Option<Response>, Exception> {
        let hex: String = values.iter().map(|v| format!("{:04X}", v)).collect::<Vec<_>>().join(" ");
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_rx_write(&self.session_id, next_seq(), 0x10, addr, &hex),
        );

        if let Some(behavior) = self.check_exception(DataArea::HoldingRegisters, addr) {
            match self.behavior_to_result(&behavior, 0x10) {
                Ok(()) => {}
                Err(Some(exc)) => return Err(exc),
                Err(None) => return Ok(None),
            }
        }

        let mut bank = self.register_bank.write().unwrap();
        let end = addr as usize + values.len();
        if end > bank.holding_registers.len() {
            return Err(Exception::IllegalDataAddress);
        }
        for (i, &v) in values.iter().enumerate() {
            bank.holding_registers[addr as usize + i] = v;
        }
        let bank_snapshot = bank.clone();
        drop(bank);

        self.emitter.push_registers(&self.session_id, bank_snapshot);
        self.emitter.push_frame(
            &self.session_id,
            RawFrame::new_slave_tx_write_ack(&self.session_id, next_seq(), 0x10, addr),
        );
        Ok(Some(Response::WriteMultipleRegisters(addr, values.len() as u16)))
    }
}

impl Service for SlaveService {
    type Request = Request<'static>;
    type Response = Option<Response>;
    type Exception = Exception;
    type Future = future::Ready<Result<Option<Response>, Exception>>;

    fn call(&self, req: Self::Request) -> Self::Future {
        future::ready(self.handle_request(req))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    fn make_service() -> SlaveService {
        let (tx, _rx) = mpsc::unbounded_channel();
        let emitter = BatchEmitterHandle::new_for_test(tx);
        let bank = Arc::new(RwLock::new(RegisterBank::new(100, 100, 100, 100)));
        let rules = Arc::new(RwLock::new(HashMap::new()));
        SlaveService::new("test".into(), bank, rules, emitter)
    }

    #[test]
    fn test_read_holding_registers() {
        let svc = make_service();
        // 预设数据
        svc.register_bank.write().unwrap().holding_registers[0] = 42;
        svc.register_bank.write().unwrap().holding_registers[1] = 100;

        let result = svc.handle_request(Request::ReadHoldingRegisters(0, 2));
        match result.unwrap().unwrap() {
            Response::ReadHoldingRegisters(vals) => {
                assert_eq!(vals, vec![42, 100]);
            }
            _ => panic!("错误的响应类型"),
        }
    }

    #[test]
    fn test_write_single_register() {
        let svc = make_service();
        let result = svc.handle_request(Request::WriteSingleRegister(5, 1234));
        assert!(result.is_ok());

        let bank = svc.register_bank.read().unwrap();
        assert_eq!(bank.holding_registers[5], 1234);
    }

    #[test]
    fn test_illegal_data_address() {
        let svc = make_service();
        // 读超出范围
        let result = svc.handle_request(Request::ReadHoldingRegisters(99, 10));
        assert!(matches!(result, Err(Exception::IllegalDataAddress)));
    }

    #[test]
    fn test_exception_rule_illegal_function() {
        let svc = make_service();
        svc.exception_rules.write().unwrap().insert(
            (DataArea::HoldingRegisters, 0),
            ExceptionBehavior::IllegalFunction,
        );

        let result = svc.handle_request(Request::ReadHoldingRegisters(0, 1));
        assert!(matches!(result, Err(Exception::IllegalFunction)));
    }

    #[test]
    fn test_exception_rule_timeout() {
        let svc = make_service();
        svc.exception_rules.write().unwrap().insert(
            (DataArea::HoldingRegisters, 0),
            ExceptionBehavior::Timeout { ms: 1000 },
        );

        // Timeout 返回 Ok(None) — 不发送响应
        let result = svc.handle_request(Request::ReadHoldingRegisters(0, 1));
        assert!(matches!(result, Ok(None)));
    }

    #[test]
    fn test_read_coils() {
        let svc = make_service();
        svc.register_bank.write().unwrap().coils[0] = true;
        svc.register_bank.write().unwrap().coils[2] = true;

        let result = svc.handle_request(Request::ReadCoils(0, 3));
        match result.unwrap().unwrap() {
            Response::ReadCoils(vals) => {
                assert_eq!(vals, vec![true, false, true]);
            }
            _ => panic!("错误的响应类型"),
        }
    }

    #[test]
    fn test_write_multiple_registers() {
        let svc = make_service();
        let values = std::borrow::Cow::Owned(vec![10u16, 20, 30]);
        let result = svc.handle_request(Request::WriteMultipleRegisters(5, values));
        assert!(result.is_ok());

        let bank = svc.register_bank.read().unwrap();
        assert_eq!(bank.holding_registers[5..8], [10, 20, 30]);
    }
}
