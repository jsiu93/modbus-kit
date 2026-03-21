/**
 * [INPUT]: 依赖 bridge/state 的 AppState
 * [INPUT]: 依赖 session/types 的所有类型
 * [INPUT]: 依赖 core/register 的 RegisterBank
 * [OUTPUT]: 对外提供所有 #[tauri::command] 函数
 * [POS]: bridge 模块的命令层，前端 invoke 的唯一入口
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use tauri::State;

use crate::bridge::state::AppState;
use crate::core::register::RegisterBank;
use crate::session::types::*;

/// 创建会话
#[tauri::command]
pub fn create_session(
    state: State<'_, AppState>,
    request: CreateSessionRequest,
) -> Result<SessionMeta, String> {
    Ok(state.session_manager.create_session(request))
}

/// 获取所有会话
#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Vec<SessionMeta> {
    state.session_manager.list_sessions()
}

/// 获取单个会话
#[tauri::command]
pub fn get_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<SessionMeta, String> {
    state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("会话不存在: {session_id}"))
}

/// 删除会话
#[tauri::command]
pub fn remove_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<bool, String> {
    Ok(state.session_manager.remove_session(&session_id))
}

/// 获取寄存器快照
#[tauri::command]
pub fn get_registers(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<RegisterBank, String> {
    state
        .session_manager
        .get_registers(&session_id)
        .ok_or_else(|| format!("会话不存在: {session_id}"))
}

/// 枚举可用串口
#[tauri::command]
pub fn list_serial_ports() -> Vec<SerialPortInfo> {
    // Phase 1: 返回模拟数据，Phase 2 接入 serialport crate
    vec![
        SerialPortInfo {
            name: "/dev/cu.usbserial-110".into(),
            description: "USB Serial (CH340)".into(),
        },
        SerialPortInfo {
            name: "/dev/cu.usbmodem-001".into(),
            description: "USB Modem".into(),
        },
    ]
}

/// 串口信息
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SerialPortInfo {
    pub name: String,
    pub description: String,
}
