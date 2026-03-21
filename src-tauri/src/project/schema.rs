/**
 * [OUTPUT]: 对外提供 ProjectSchema, SessionSnapshot
 * [POS]: project 模块的工程文件结构定义
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use serde::{Deserialize, Serialize};

use crate::session::types::*;

/// 工程文件顶层结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSchema {
    pub version: String,
    pub name: String,
    pub sessions: Vec<SessionSnapshot>,
}

/// 单个会话的持久化快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub name: String,
    pub role: SessionRole,
    pub config: SessionConfig,
    pub poll_definitions: Vec<PollDefinition>,
}
