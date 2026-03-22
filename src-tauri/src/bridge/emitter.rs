/**
 * [INPUT]: 依赖 tauri::AppHandle, core/frame, core/register, session/types
 * [OUTPUT]: 对外提供 BatchEmitter, BatchEmitterHandle
 * [POS]: bridge 模块的事件聚合器，150ms 节流批量推送前端事件
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::core::frame::RawFrame;
use crate::core::register::RegisterBank;
use crate::session::types::{SessionId, SessionStatus};

/// Rust 侧每会话帧日志上限
const FRAME_RING_CAPACITY: usize = 50_000;

// ── 前端事件载荷 ──

#[derive(Clone, Serialize)]
pub struct RegisterUpdatePayload {
    pub session_id: SessionId,
    pub bank: RegisterBank,
}

#[derive(Clone, Serialize)]
pub struct FrameBatchPayload {
    pub session_id: SessionId,
    pub frames: Vec<RawFrame>,
}

#[derive(Clone, Serialize)]
pub struct StatusChangePayload {
    pub session_id: SessionId,
    pub status: SessionStatus,
    pub error_msg: Option<String>,
}

// ── 内部消息 ──

pub(crate) enum EmitterMsg {
    Frame(SessionId, RawFrame),
    Registers(SessionId, RegisterBank),
    Status(StatusChangePayload),
}

// ── Handle (Clone, 给 MasterTask 持有) ──

#[derive(Clone)]
pub struct BatchEmitterHandle {
    tx: mpsc::UnboundedSender<EmitterMsg>,
}

impl BatchEmitterHandle {
    pub fn push_frame(&self, session_id: &str, frame: RawFrame) {
        let _ = self.tx.send(EmitterMsg::Frame(session_id.to_string(), frame));
    }

    pub fn push_registers(&self, session_id: &str, bank: RegisterBank) {
        let _ = self.tx.send(EmitterMsg::Registers(session_id.to_string(), bank));
    }

    pub fn push_status(&self, session_id: &str, status: SessionStatus, error_msg: Option<String>) {
        let _ = self.tx.send(EmitterMsg::Status(StatusChangePayload {
            session_id: session_id.to_string(),
            status,
            error_msg,
        }));
    }

    /// 测试用构造器（不需要 AppHandle）
    #[cfg(test)]
    pub fn new_for_test(tx: mpsc::UnboundedSender<EmitterMsg>) -> Self {
        Self { tx }
    }
}

// ── Emitter Task ──

pub struct BatchEmitter {
    rx: mpsc::UnboundedReceiver<EmitterMsg>,
    app: AppHandle,
    frame_buffer: HashMap<SessionId, Vec<RawFrame>>,
    register_latest: HashMap<SessionId, RegisterBank>,
    status_queue: Vec<StatusChangePayload>,
    frame_ring: HashMap<SessionId, VecDeque<RawFrame>>,
}

impl BatchEmitter {
    pub fn new(app: AppHandle) -> (Self, BatchEmitterHandle) {
        let (tx, rx) = mpsc::unbounded_channel();
        let emitter = Self {
            rx,
            app,
            frame_buffer: HashMap::new(),
            register_latest: HashMap::new(),
            status_queue: Vec::new(),
            frame_ring: HashMap::new(),
        };
        let handle = BatchEmitterHandle { tx };
        (emitter, handle)
    }

    /// 主运行循环 — 150ms 间隔 flush
    pub async fn run(mut self) {
        let mut interval = tokio::time::interval(Duration::from_millis(150));
        loop {
            tokio::select! {
                Some(msg) = self.rx.recv() => self.buffer(msg),
                _ = interval.tick() => self.flush(),
            }
        }
    }

    fn buffer(&mut self, msg: EmitterMsg) {
        match msg {
            EmitterMsg::Frame(sid, frame) => {
                // ring buffer 持久存储
                let ring = self.frame_ring.entry(sid.clone()).or_insert_with(VecDeque::new);
                ring.push_back(frame.clone());
                if ring.len() > FRAME_RING_CAPACITY {
                    ring.pop_front();
                }
                // flush buffer
                self.frame_buffer.entry(sid).or_default().push(frame);
            }
            EmitterMsg::Registers(sid, bank) => {
                // 只保留最新快照
                self.register_latest.insert(sid, bank);
            }
            EmitterMsg::Status(payload) => {
                // 状态变更立即 flush（不等 150ms）
                let _ = self.app.emit("session:status", &payload);
            }
        }
    }

    fn flush(&mut self) {
        // flush 帧日志
        for (sid, frames) in self.frame_buffer.drain() {
            if frames.is_empty() {
                continue;
            }
            let payload = FrameBatchPayload {
                session_id: sid,
                frames,
            };
            let _ = self.app.emit("session:frames", &payload);
        }

        // flush 寄存器快照
        for (sid, bank) in self.register_latest.drain() {
            let payload = RegisterUpdatePayload {
                session_id: sid,
                bank,
            };
            let _ = self.app.emit("session:registers", &payload);
        }
    }
}
