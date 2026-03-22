/**
 * [INPUT]: 依赖 session/types 的 PollDefinition
 * [OUTPUT]: 对外提供 PollScheduler, PollJob
 * [POS]: polling 模块的调度核心，管理多组轮询的时序编排
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use std::time::Duration;
use tokio::time::Instant;

use crate::session::types::PollDefinition;

/// 到期的轮询任务
#[derive(Debug, Clone)]
pub struct PollJob {
    pub index: usize,
    pub function_code: u8,
    pub start_address: u16,
    pub quantity: u16,
}

/// 单个轮询槽位的运行时状态
struct PollSlot {
    def: PollDefinition,
    next_due: Instant,
    consecutive_errors: u32,
    base_interval: Duration,
}

impl PollSlot {
    fn new(def: PollDefinition) -> Self {
        let base_interval = Duration::from_millis(def.interval_ms.max(50));
        Self {
            def,
            next_due: Instant::now(),
            consecutive_errors: 0,
            base_interval,
        }
    }

    /// 当前有效间隔（指数退避：2^errors 倍，上限 10x）
    fn effective_interval(&self) -> Duration {
        if self.consecutive_errors == 0 {
            return self.base_interval;
        }
        let factor = (1u32 << self.consecutive_errors.min(4)).min(10) as u32;
        self.base_interval * factor
    }

    fn advance_success(&mut self) {
        self.consecutive_errors = 0;
        self.next_due = Instant::now() + self.base_interval;
    }

    fn advance_error(&mut self) {
        self.consecutive_errors += 1;
        self.next_due = Instant::now() + self.effective_interval();
    }
}

/// 多轮询组调度器
pub struct PollScheduler {
    slots: Vec<PollSlot>,
    active: bool,
}

impl PollScheduler {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            active: false,
        }
    }

    /// 加载轮询定义并启动
    pub fn start(&mut self, definitions: Vec<PollDefinition>) {
        self.slots = definitions
            .into_iter()
            .filter(|d| d.enabled)
            .map(PollSlot::new)
            .collect();
        self.active = !self.slots.is_empty();
    }

    /// 停止所有轮询
    pub fn stop(&mut self) {
        self.active = false;
        self.slots.clear();
    }

    pub fn is_active(&self) -> bool {
        self.active && !self.slots.is_empty()
    }

    /// 等待最近到期的轮询任务，返回 PollJob
    /// 无活跃轮询时永久挂起（让 select! 忽略此分支）
    pub async fn next_due(&mut self) -> PollJob {
        if !self.is_active() {
            // 永久挂起 — select! 会走其他分支
            return std::future::pending().await;
        }

        // 找最早到期的 slot
        let (idx, nearest_due) = self
            .slots
            .iter()
            .enumerate()
            .min_by_key(|(_, s)| s.next_due)
            .map(|(i, s)| (i, s.next_due))
            .unwrap();

        tokio::time::sleep_until(nearest_due).await;

        let slot = &self.slots[idx];
        PollJob {
            index: idx,
            function_code: slot.def.function_code,
            start_address: slot.def.start_address,
            quantity: slot.def.quantity,
        }
    }

    /// 标记轮询成功，重置退避
    pub fn mark_success(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.advance_success();
        }
    }

    /// 标记轮询失败，触发指数退避
    pub fn mark_error(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.advance_error();
        }
    }

    /// 获取某 slot 的连续错误次数
    pub fn consecutive_errors(&self, index: usize) -> u32 {
        self.slots.get(index).map_or(0, |s| s.consecutive_errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_def(fc: u8, addr: u16, qty: u16, interval_ms: u64) -> PollDefinition {
        PollDefinition {
            function_code: fc,
            start_address: addr,
            quantity: qty,
            interval_ms,
            enabled: true,
        }
    }

    #[test]
    fn test_start_activates() {
        let mut s = PollScheduler::new();
        assert!(!s.is_active());

        s.start(vec![make_def(3, 0, 10, 100)]);
        assert!(s.is_active());
    }

    #[test]
    fn test_stop_deactivates() {
        let mut s = PollScheduler::new();
        s.start(vec![make_def(3, 0, 10, 100)]);
        s.stop();
        assert!(!s.is_active());
    }

    #[test]
    fn test_disabled_poll_filtered() {
        let mut s = PollScheduler::new();
        let mut def = make_def(3, 0, 10, 100);
        def.enabled = false;
        s.start(vec![def]);
        assert!(!s.is_active());
    }

    #[test]
    fn test_exponential_backoff() {
        let mut slot = PollSlot::new(make_def(3, 0, 10, 100));
        assert_eq!(slot.effective_interval(), Duration::from_millis(100));

        slot.consecutive_errors = 1;
        assert_eq!(slot.effective_interval(), Duration::from_millis(200));

        slot.consecutive_errors = 2;
        assert_eq!(slot.effective_interval(), Duration::from_millis(400));

        slot.consecutive_errors = 3;
        assert_eq!(slot.effective_interval(), Duration::from_millis(800));

        // 上限 10x
        slot.consecutive_errors = 10;
        assert_eq!(slot.effective_interval(), Duration::from_millis(1000));
    }

    #[test]
    fn test_mark_success_resets_backoff() {
        let mut s = PollScheduler::new();
        s.start(vec![make_def(3, 0, 10, 100)]);
        s.mark_error(0);
        s.mark_error(0);
        assert_eq!(s.consecutive_errors(0), 2);
        s.mark_success(0);
        assert_eq!(s.consecutive_errors(0), 0);
    }

    #[tokio::test]
    async fn test_next_due_returns_job() {
        let mut s = PollScheduler::new();
        s.start(vec![make_def(3, 100, 10, 50)]);

        let job = s.next_due().await;
        assert_eq!(job.function_code, 3);
        assert_eq!(job.start_address, 100);
        assert_eq!(job.quantity, 10);
    }

    #[tokio::test]
    async fn test_multiple_polls_nearest_first() {
        let mut s = PollScheduler::new();
        s.start(vec![
            make_def(3, 0, 10, 50),
            make_def(4, 100, 5, 50),
        ]);

        // 两个都立即到期，取 index 最小的（min_by_key 稳定）
        let job = s.next_due().await;
        assert_eq!(job.index, 0);
    }
}
