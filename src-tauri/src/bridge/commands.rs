/**
 * [INPUT]: 依赖 bridge/state, session/types, session/master_task, core/register, transport, bridge/emitter
 * [OUTPUT]: 对外提供所有 #[tauri::command] 函数
 * [POS]: bridge 模块的命令层，前端 invoke 的唯一入口
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use tauri::{AppHandle, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::bridge::state::AppState;
use crate::core::register::{ByteOrder, DisplayFormat, RegisterBank};
use crate::session::master_task::MasterTask;
use crate::session::types::*;
use crate::serial;
use crate::transport;

// ── 会话 CRUD ──

#[tauri::command]
pub fn create_session(
    state: State<'_, AppState>,
    request: CreateSessionRequest,
) -> Result<SessionMeta, String> {
    Ok(state.session_manager.create_session(request))
}

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Vec<SessionMeta> {
    state.session_manager.list_sessions()
}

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

#[tauri::command]
pub fn remove_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<bool, String> {
    Ok(state.session_manager.remove_session(&session_id))
}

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

#[tauri::command]
pub fn list_serial_ports() -> Vec<serial::SerialPortInfo> {
    serial::list_ports()
}

// ── 连接管理 ──

#[tauri::command]
pub async fn connect_session(
    state: State<'_, AppState>,
    _app: AppHandle,
    session_id: String,
) -> Result<SessionMeta, String> {
    // 读取配置（锁在 await 前释放）
    let config = state
        .session_manager
        .get_config(&session_id)
        .ok_or_else(|| format!("会话不存在: {session_id}"))?;

    // 防止重复连接
    if state.session_manager.has_handle(&session_id) {
        return Err("会话已连接".into());
    }

    state.session_manager.set_status(&session_id, SessionStatus::Connecting);
    let emitter = state.emitter_handle.clone();
    emitter.push_status(&session_id, SessionStatus::Connecting, None);

    // 建立连接（异步 IO，不持锁）
    let ctx = match &config {
        SessionConfig::Tcp(tcp) => transport::tcp::connect(tcp).await,
        SessionConfig::Rtu(rtu) => transport::rtu::connect(rtu).await,
    }
    .map_err(|e| {
        state.session_manager.set_status(&session_id, SessionStatus::Error);
        emitter.push_status(&session_id, SessionStatus::Error, Some(e.to_string()));
        e.to_string()
    })?;

    // 创建 MasterTask
    let (cmd_tx, cmd_rx) = mpsc::channel(32);
    let cancel = CancellationToken::new();
    let task = MasterTask::new(
        session_id.clone(),
        ctx,
        cmd_rx,
        cancel.clone(),
        emitter.clone(),
    );

    // spawn 独立 tokio task
    tokio::spawn(task.run());

    // 存储 handle
    let handle = SessionHandle {
        command_tx: cmd_tx,
        cancel_token: cancel,
    };
    state.session_manager.set_handle(&session_id, handle);
    state.session_manager.set_status(&session_id, SessionStatus::Connected);
    emitter.push_status(&session_id, SessionStatus::Connected, None);

    state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| "会话状态异常".into())
}

#[tauri::command]
pub async fn disconnect_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let handle = state
        .session_manager
        .take_handle(&session_id)
        .ok_or_else(|| "会话未连接".to_string())?;

    // 通知 MasterTask 退出
    handle.cancel_token.cancel();

    state.session_manager.set_status(&session_id, SessionStatus::Disconnected);
    state.emitter_handle.push_status(&session_id, SessionStatus::Disconnected, None);
    Ok(())
}

// ── 轮询控制 ──

#[tauri::command]
pub async fn start_polling(
    state: State<'_, AppState>,
    session_id: String,
    definitions: Vec<PollDefinition>,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::StartPolling(definitions)).await
}

#[tauri::command]
pub async fn stop_polling(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::StopPolling).await
}

// ── 写操作 ──

#[tauri::command]
pub async fn write_single_coil(
    state: State<'_, AppState>,
    session_id: String,
    address: u16,
    value: bool,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::WriteSingleCoil { address, value }).await
}

#[tauri::command]
pub async fn write_single_register(
    state: State<'_, AppState>,
    session_id: String,
    address: u16,
    value: u16,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::WriteSingleRegister { address, value }).await
}

#[tauri::command]
pub async fn write_multiple_coils(
    state: State<'_, AppState>,
    session_id: String,
    address: u16,
    values: Vec<bool>,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::WriteMultipleCoils { address, values }).await
}

#[tauri::command]
pub async fn write_multiple_registers(
    state: State<'_, AppState>,
    session_id: String,
    address: u16,
    values: Vec<u16>,
) -> Result<(), String> {
    send_command(&state, &session_id, MasterCommand::WriteMultipleRegisters { address, values }).await
}

// ── 配置更新 ──

#[tauri::command]
pub fn update_session_config(
    state: State<'_, AppState>,
    session_id: String,
    config: SessionConfig,
) -> Result<SessionMeta, String> {
    state.session_manager.update_config(&session_id, config);
    state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("会话不存在: {session_id}"))
}

#[tauri::command]
pub fn update_display_format(
    state: State<'_, AppState>,
    session_id: String,
    format: DisplayFormat,
    byte_order: ByteOrder,
) -> Result<SessionMeta, String> {
    state
        .session_manager
        .update_display(&session_id, format, byte_order)
        .ok_or_else(|| format!("会话不存在: {session_id}"))
}

// ── 工具函数 ──

/// 通过 command channel 向 MasterTask 发送命令
async fn send_command(state: &AppState, session_id: &str, cmd: MasterCommand) -> Result<(), String> {
    let tx = state
        .session_manager
        .get_command_tx(session_id)
        .ok_or_else(|| "会话未连接".to_string())?;
    tx.send(cmd)
        .await
        .map_err(|_| "MasterTask 已退出".to_string())
}
