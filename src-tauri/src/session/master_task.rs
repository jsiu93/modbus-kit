/**
 * [INPUT]: 依赖 tokio_modbus::client::Context, polling/scheduler, bridge/emitter, core/frame, core/register
 * [OUTPUT]: 对外提供 MasterTask
 * [POS]: session 模块的 Master 运行循环，每个连接一个 tokio task，独占 Context
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use tokio::sync::mpsc;
use tokio_modbus::client::{Reader, Writer};
use tokio_util::sync::CancellationToken;

use crate::bridge::emitter::BatchEmitterHandle;
use crate::core::frame::RawFrame;
use crate::core::register::RegisterBank;
use crate::polling::scheduler::{PollJob, PollScheduler};
use crate::session::types::{MasterCommand, SessionId, SessionStatus};

/// 全局帧序号生成器
static GLOBAL_FRAME_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_seq() -> u64 {
    GLOBAL_FRAME_SEQ.fetch_add(1, Ordering::Relaxed)
}

/// 解包 tokio-modbus 嵌套 Result
/// 外层: transport/IO 错误; 内层: Modbus 异常码
fn unwrap_mb<T>(
    result: std::result::Result<std::result::Result<T, tokio_modbus::Exception>, tokio_modbus::Error>,
) -> std::result::Result<T, String> {
    match result {
        Ok(Ok(val)) => Ok(val),
        Ok(Err(exc)) => Err(format!("Modbus 异常: {exc:?}")),
        Err(err) => Err(format!("通信错误: {err}")),
    }
}

/// Master 运行循环 — 独占 tokio_modbus Context
pub struct MasterTask {
    session_id: SessionId,
    ctx: tokio_modbus::client::Context,
    scheduler: PollScheduler,
    cmd_rx: mpsc::Receiver<MasterCommand>,
    cancel: CancellationToken,
    emitter: BatchEmitterHandle,
    register_bank: Arc<std::sync::RwLock<RegisterBank>>,
}

impl MasterTask {
    pub fn new(
        session_id: SessionId,
        ctx: tokio_modbus::client::Context,
        cmd_rx: mpsc::Receiver<MasterCommand>,
        cancel: CancellationToken,
        emitter: BatchEmitterHandle,
    ) -> Self {
        Self {
            session_id,
            ctx,
            scheduler: PollScheduler::new(),
            cmd_rx,
            cancel,
            emitter,
            register_bank: Arc::new(std::sync::RwLock::new(RegisterBank::default())),
        }
    }

    pub async fn run(mut self) {
        log::info!("MasterTask 启动: {}", self.session_id);

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => {
                    log::info!("MasterTask 收到取消信号: {}", self.session_id);
                    break;
                }
                Some(cmd) = self.cmd_rx.recv() => {
                    if self.handle_command(cmd).await {
                        break;
                    }
                }
                job = self.scheduler.next_due() => {
                    self.execute_poll(job).await;
                }
            }
        }

        let _ = self.ctx.disconnect().await;
        log::info!("MasterTask 退出: {}", self.session_id);
    }

    async fn handle_command(&mut self, cmd: MasterCommand) -> bool {
        match cmd {
            MasterCommand::StartPolling(defs) => {
                log::info!("启动轮询: {} 组定义", defs.len());
                self.scheduler.start(defs);
                self.emitter.push_status(&self.session_id, SessionStatus::Polling, None);
                false
            }
            MasterCommand::StopPolling => {
                self.scheduler.stop();
                self.emitter.push_status(&self.session_id, SessionStatus::Connected, None);
                false
            }
            MasterCommand::WriteSingleCoil { address, value } => {
                self.do_write_single_coil(address, value).await;
                false
            }
            MasterCommand::WriteSingleRegister { address, value } => {
                self.do_write_single_register(address, value).await;
                false
            }
            MasterCommand::WriteMultipleCoils { address, values } => {
                self.do_write_multiple_coils(address, &values).await;
                false
            }
            MasterCommand::WriteMultipleRegisters { address, values } => {
                self.do_write_multiple_registers(address, &values).await;
                false
            }
            MasterCommand::Disconnect => true,
        }
    }

    async fn execute_poll(&mut self, job: PollJob) {
        let sid = self.session_id.clone();

        self.emitter.push_frame(&sid, RawFrame::new_tx(&sid, next_seq(), job.function_code, job.start_address, job.quantity));

        let result = match job.function_code {
            0x01 => self.poll_coils(&sid, job.start_address, job.quantity, false).await,
            0x02 => self.poll_coils(&sid, job.start_address, job.quantity, true).await,
            0x03 => self.poll_registers(&sid, job.start_address, job.quantity, false).await,
            0x04 => self.poll_registers(&sid, job.start_address, job.quantity, true).await,
            fc => Err(format!("不支持的功能码: 0x{:02X}", fc)),
        };

        match result {
            Ok(()) => self.scheduler.mark_success(job.index),
            Err(e) => {
                self.emitter.push_frame(&sid, RawFrame::new_error(&sid, next_seq(), job.function_code, &e));
                self.scheduler.mark_error(job.index);
                if self.scheduler.consecutive_errors(job.index) >= 5 {
                    self.emitter.push_status(&sid, SessionStatus::Error, Some(e));
                }
            }
        }
    }

    // ── 读操作（线圈/离散输入） ──

    async fn poll_coils(&mut self, sid: &str, addr: u16, qty: u16, discrete: bool) -> std::result::Result<(), String> {
        let (fc, values) = if discrete {
            (0x02, unwrap_mb(self.ctx.read_discrete_inputs(addr, qty).await)?)
        } else {
            (0x01, unwrap_mb(self.ctx.read_coils(addr, qty).await)?)
        };

        self.emitter.push_frame(sid, RawFrame::new_rx_coils(sid, next_seq(), fc, &values));

        if let Ok(mut bank) = self.register_bank.write() {
            let target = if discrete { &mut bank.discrete_inputs } else { &mut bank.coils };
            for (i, &v) in values.iter().enumerate() {
                let idx = addr as usize + i;
                if idx < target.len() {
                    target[idx] = v;
                }
            }
            self.emitter.push_registers(sid, bank.clone());
        }
        Ok(())
    }

    // ── 读操作（保持寄存器/输入寄存器） ──

    async fn poll_registers(&mut self, sid: &str, addr: u16, qty: u16, input: bool) -> std::result::Result<(), String> {
        let (fc, values) = if input {
            (0x04, unwrap_mb(self.ctx.read_input_registers(addr, qty).await)?)
        } else {
            (0x03, unwrap_mb(self.ctx.read_holding_registers(addr, qty).await)?)
        };

        self.emitter.push_frame(sid, RawFrame::new_rx_registers(sid, next_seq(), fc, &values));

        if let Ok(mut bank) = self.register_bank.write() {
            let target = if input { &mut bank.input_registers } else { &mut bank.holding_registers };
            for (i, &v) in values.iter().enumerate() {
                let idx = addr as usize + i;
                if idx < target.len() {
                    target[idx] = v;
                }
            }
            self.emitter.push_registers(sid, bank.clone());
        }
        Ok(())
    }

    // ── 写操作 ──

    async fn do_write_single_coil(&mut self, addr: u16, value: bool) {
        let sid = self.session_id.clone();
        let data_hex = if value { "FF00" } else { "0000" };
        self.emitter.push_frame(&sid, RawFrame::new_tx_write(&sid, next_seq(), 0x05, addr, data_hex));

        match unwrap_mb(self.ctx.write_single_coil(addr, value).await) {
            Ok(()) => self.emitter.push_frame(&sid, RawFrame::new_rx_write_ack(&sid, next_seq(), 0x05, addr)),
            Err(e) => self.emitter.push_frame(&sid, RawFrame::new_error(&sid, next_seq(), 0x05, &e)),
        }
    }

    async fn do_write_single_register(&mut self, addr: u16, value: u16) {
        let sid = self.session_id.clone();
        self.emitter.push_frame(&sid, RawFrame::new_tx_write(&sid, next_seq(), 0x06, addr, &format!("{:04X}", value)));

        match unwrap_mb(self.ctx.write_single_register(addr, value).await) {
            Ok(()) => self.emitter.push_frame(&sid, RawFrame::new_rx_write_ack(&sid, next_seq(), 0x06, addr)),
            Err(e) => self.emitter.push_frame(&sid, RawFrame::new_error(&sid, next_seq(), 0x06, &e)),
        }
    }

    async fn do_write_multiple_coils(&mut self, addr: u16, values: &[bool]) {
        let sid = self.session_id.clone();
        self.emitter.push_frame(&sid, RawFrame::new_tx_write(&sid, next_seq(), 0x0F, addr, &format!("qty={}", values.len())));

        match unwrap_mb(self.ctx.write_multiple_coils(addr, values).await) {
            Ok(()) => self.emitter.push_frame(&sid, RawFrame::new_rx_write_ack(&sid, next_seq(), 0x0F, addr)),
            Err(e) => self.emitter.push_frame(&sid, RawFrame::new_error(&sid, next_seq(), 0x0F, &e)),
        }
    }

    async fn do_write_multiple_registers(&mut self, addr: u16, values: &[u16]) {
        let sid = self.session_id.clone();
        let hex: String = values.iter().map(|v| format!("{:04X}", v)).collect::<Vec<_>>().join(" ");
        self.emitter.push_frame(&sid, RawFrame::new_tx_write(&sid, next_seq(), 0x10, addr, &hex));

        match unwrap_mb(self.ctx.write_multiple_registers(addr, values).await) {
            Ok(()) => self.emitter.push_frame(&sid, RawFrame::new_rx_write_ack(&sid, next_seq(), 0x10, addr)),
            Err(e) => self.emitter.push_frame(&sid, RawFrame::new_error(&sid, next_seq(), 0x10, &e)),
        }
    }
}
