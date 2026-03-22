/**
 * [INPUT]: 依赖 tokio_modbus::server, session/slave_service, bridge/emitter, core/register, session/types
 * [OUTPUT]: 对外提供 SlaveTask
 * [POS]: session 模块的 Slave 运行循环，每个 Slave session 一个 tokio task，管理 TCP/RTU 监听生命周期
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::bridge::emitter::BatchEmitterHandle;
use crate::core::register::{DataArea, RegisterBank};
use crate::session::slave_service::SlaveService;
use crate::session::types::*;

/// Slave 运行循环 — 每个 Slave session 一个 tokio task
pub struct SlaveTask {
    session_id: SessionId,
    config: SessionConfig,
    cmd_rx: mpsc::Receiver<SlaveCommand>,
    cancel: CancellationToken,
    emitter: BatchEmitterHandle,
    register_bank: Arc<RwLock<RegisterBank>>,
    exception_rules: Arc<RwLock<ExceptionRuleMap>>,
}

impl SlaveTask {
    /// 创建 SlaveTask，返回 (Self, 共享 RegisterBank, 共享 ExceptionRules)
    pub fn new(
        session_id: SessionId,
        config: SessionConfig,
        cmd_rx: mpsc::Receiver<SlaveCommand>,
        cancel: CancellationToken,
        emitter: BatchEmitterHandle,
    ) -> (Self, Arc<RwLock<RegisterBank>>, Arc<RwLock<ExceptionRuleMap>>) {
        let register_bank = Arc::new(RwLock::new(RegisterBank::new(1000, 1000, 1000, 1000)));
        let exception_rules = Arc::new(RwLock::new(HashMap::new()));
        let task = Self {
            session_id,
            config,
            cmd_rx,
            cancel,
            emitter,
            register_bank: register_bank.clone(),
            exception_rules: exception_rules.clone(),
        };
        (task, register_bank, exception_rules)
    }

    pub async fn run(mut self) {
        log::info!("SlaveTask 启动: {}", self.session_id);

        let service = SlaveService::new(
            self.session_id.clone(),
            self.register_bank.clone(),
            self.exception_rules.clone(),
            self.emitter.clone(),
        );

        // clone config 避免借用冲突（run_tcp/run_rtu 需要 &mut self）
        let config = self.config.clone();
        match &config {
            SessionConfig::Tcp(tcp) => self.run_tcp(service, tcp.port).await,
            SessionConfig::Rtu(rtu) => self.run_rtu(service, rtu).await,
        }

        self.emitter.push_status(&self.session_id, SessionStatus::Idle, None);
        log::info!("SlaveTask 退出: {}", self.session_id);
    }

    async fn run_tcp(&mut self, service: SlaveService, port: u16) {
        let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(l) => {
                log::info!("Slave TCP 监听: {}", addr);
                l
            }
            Err(e) => {
                log::error!("Slave TCP bind 失败: {}", e);
                self.emitter.push_status(
                    &self.session_id,
                    SessionStatus::Error,
                    Some(format!("绑定端口失败: {e}")),
                );
                return;
            }
        };

        self.emitter.push_status(&self.session_id, SessionStatus::Listening, None);

        let server = tokio_modbus::server::tcp::Server::new(listener);
        let svc = Arc::new(service);
        let cancel = self.cancel.clone();

        // 闭包需要比 select! 更长的生命周期
        let on_connected = |stream, _socket_addr: SocketAddr| {
            let svc = Arc::clone(&svc);
            async move { Ok(Some((svc, stream))) }
        };
        let abort = Box::pin(cancel.cancelled_owned());

        // serve_until + process_commands 并行
        tokio::select! {
            result = server.serve_until(
                &on_connected,
                |err| log::error!("Slave TCP 处理错误: {err}"),
                abort,
            ) => {
                if let Err(e) = result {
                    log::error!("Slave TCP server 错误: {e}");
                    self.emitter.push_status(
                        &self.session_id,
                        SessionStatus::Error,
                        Some(e.to_string()),
                    );
                }
            }
            _ = self.process_commands() => {}
        }
    }

    async fn run_rtu(&mut self, service: SlaveService, rtu: &RtuConfig) {
        let builder = tokio_serial::new(&rtu.port_name, rtu.baud_rate)
            .data_bits(to_data_bits(rtu.data_bits))
            .stop_bits(to_stop_bits(rtu.stop_bits))
            .parity(to_parity(&rtu.parity));

        let stream = match tokio_serial::SerialStream::open(&builder) {
            Ok(s) => s,
            Err(e) => {
                log::error!("Slave RTU 串口打开失败: {}", e);
                self.emitter.push_status(
                    &self.session_id,
                    SessionStatus::Error,
                    Some(format!("串口打开失败: {e}")),
                );
                return;
            }
        };

        self.emitter.push_status(&self.session_id, SessionStatus::Listening, None);

        let server = tokio_modbus::server::rtu::Server::new(stream);
        let cancel = self.cancel.clone();

        tokio::select! {
            result = server.serve_until(service, Box::pin(cancel.cancelled_owned())) => {
                if let Err(e) = result {
                    log::error!("Slave RTU server 错误: {e}");
                    self.emitter.push_status(
                        &self.session_id,
                        SessionStatus::Error,
                        Some(e.to_string()),
                    );
                }
            }
            _ = self.process_commands() => {}
        }
    }

    /// 处理用户命令（寄存器编辑、异常规则变更）
    async fn process_commands(&mut self) {
        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break,
                cmd = self.cmd_rx.recv() => {
                    match cmd {
                        Some(cmd) => self.handle_command(cmd),
                        None => break,
                    }
                }
            }
        }
    }

    fn handle_command(&self, cmd: SlaveCommand) {
        match cmd {
            SlaveCommand::SetRegister { area, address, value } => {
                if let Ok(mut bank) = self.register_bank.write() {
                    let target = match area {
                        DataArea::HoldingRegisters => &mut bank.holding_registers,
                        DataArea::InputRegisters => &mut bank.input_registers,
                        _ => return,
                    };
                    if (address as usize) < target.len() {
                        target[address as usize] = value;
                    }
                    self.emitter.push_registers(&self.session_id, bank.clone());
                }
            }
            SlaveCommand::SetCoil { area, address, value } => {
                if let Ok(mut bank) = self.register_bank.write() {
                    let target = match area {
                        DataArea::Coils => &mut bank.coils,
                        DataArea::DiscreteInputs => &mut bank.discrete_inputs,
                        _ => return,
                    };
                    if (address as usize) < target.len() {
                        target[address as usize] = value;
                    }
                    self.emitter.push_registers(&self.session_id, bank.clone());
                }
            }
            SlaveCommand::SetRegisters { area, address, values } => {
                if let Ok(mut bank) = self.register_bank.write() {
                    let target = match area {
                        DataArea::HoldingRegisters => &mut bank.holding_registers,
                        DataArea::InputRegisters => &mut bank.input_registers,
                        _ => return,
                    };
                    for (i, &v) in values.iter().enumerate() {
                        let idx = address as usize + i;
                        if idx < target.len() { target[idx] = v; }
                    }
                    self.emitter.push_registers(&self.session_id, bank.clone());
                }
            }
            SlaveCommand::SetCoils { area, address, values } => {
                if let Ok(mut bank) = self.register_bank.write() {
                    let target = match area {
                        DataArea::Coils => &mut bank.coils,
                        DataArea::DiscreteInputs => &mut bank.discrete_inputs,
                        _ => return,
                    };
                    for (i, &v) in values.iter().enumerate() {
                        let idx = address as usize + i;
                        if idx < target.len() { target[idx] = v; }
                    }
                    self.emitter.push_registers(&self.session_id, bank.clone());
                }
            }
            SlaveCommand::SetExceptionRule { area, address, behavior } => {
                if let Ok(mut rules) = self.exception_rules.write() {
                    match behavior {
                        ExceptionBehavior::Normal => { rules.remove(&(area, address)); }
                        _ => { rules.insert((area, address), behavior); }
                    }
                }
            }
            SlaveCommand::ClearExceptionRules => {
                if let Ok(mut rules) = self.exception_rules.write() {
                    rules.clear();
                }
            }
            SlaveCommand::Stop => {
                self.cancel.cancel();
            }
        }
    }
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
