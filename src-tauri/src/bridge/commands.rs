/**
 * [INPUT]: 依赖 bridge/state, session/types, session/master_task, session/slave_task, core/register, transport, bridge/emitter
 * [OUTPUT]: 对外提供所有 #[tauri::command] 函数（Master 16 条 + Slave 8 条 = 24 条）
 * [POS]: bridge 模块的命令层，前端 invoke 的唯一入口
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use tauri::{AppHandle, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::bridge::state::AppState;
use crate::core::register::{ByteOrder, DataArea, DisplayFormat, RegisterBank};
use crate::session::master_task::MasterTask;
use crate::session::slave_task::SlaveTask;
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

/// 通过 command channel 向 SlaveTask 发送命令
async fn send_slave_command(state: &AppState, session_id: &str, cmd: SlaveCommand) -> Result<(), String> {
    let tx = state
        .session_manager
        .get_slave_command_tx(session_id)
        .ok_or_else(|| "Slave 未监听".to_string())?;
    tx.send(cmd)
        .await
        .map_err(|_| "SlaveTask 已退出".to_string())
}

// ── Slave 监听管理 ──

#[tauri::command]
pub async fn start_slave(
    state: State<'_, AppState>,
    _app: AppHandle,
    session_id: String,
) -> Result<SessionMeta, String> {
    let config = state
        .session_manager
        .get_config(&session_id)
        .ok_or_else(|| format!("会话不存在: {session_id}"))?;

    if state.session_manager.has_slave_handle(&session_id) {
        return Err("Slave 已在监听".into());
    }

    let emitter = state.emitter_handle.clone();
    let (cmd_tx, cmd_rx) = mpsc::channel(32);
    let cancel = CancellationToken::new();

    let (task, register_bank, exception_rules) = SlaveTask::new(
        session_id.clone(),
        config,
        cmd_rx,
        cancel.clone(),
        emitter,
    );

    tokio::spawn(task.run());

    // 推送初始寄存器快照，让前端立即显示
    let initial_bank = register_bank.read().unwrap().clone();

    let handle = SlaveHandle {
        command_tx: cmd_tx,
        cancel_token: cancel,
        register_bank,
        exception_rules,
    };
    state.session_manager.set_slave_handle(&session_id, handle);
    state.session_manager.set_status(&session_id, SessionStatus::Listening);
    state.emitter_handle.push_registers(&session_id, initial_bank);

    state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| "会话状态异常".into())
}

#[tauri::command]
pub async fn stop_slave(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let handle = state
        .session_manager
        .take_slave_handle(&session_id)
        .ok_or_else(|| "Slave 未在监听".to_string())?;

    handle.cancel_token.cancel();
    state.session_manager.set_status(&session_id, SessionStatus::Idle);
    state.emitter_handle.push_status(&session_id, SessionStatus::Idle, None);
    Ok(())
}

// ── Slave 寄存器操作 ──

#[tauri::command]
pub async fn set_slave_register(
    state: State<'_, AppState>,
    session_id: String,
    area: DataArea,
    address: u16,
    value: u16,
) -> Result<(), String> {
    send_slave_command(&state, &session_id, SlaveCommand::SetRegister { area, address, value }).await
}

#[tauri::command]
pub async fn set_slave_registers(
    state: State<'_, AppState>,
    session_id: String,
    area: DataArea,
    address: u16,
    values: Vec<u16>,
) -> Result<(), String> {
    send_slave_command(&state, &session_id, SlaveCommand::SetRegisters { area, address, values }).await
}

#[tauri::command]
pub async fn set_slave_coil(
    state: State<'_, AppState>,
    session_id: String,
    area: DataArea,
    address: u16,
    value: bool,
) -> Result<(), String> {
    send_slave_command(&state, &session_id, SlaveCommand::SetCoil { area, address, value }).await
}

// ── 异常规则 ──

#[tauri::command]
pub async fn set_exception_rule(
    state: State<'_, AppState>,
    session_id: String,
    area: DataArea,
    address: u16,
    behavior: ExceptionBehavior,
) -> Result<(), String> {
    send_slave_command(&state, &session_id, SlaveCommand::SetExceptionRule { area, address, behavior }).await
}

#[tauri::command]
pub async fn clear_exception_rules(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    send_slave_command(&state, &session_id, SlaveCommand::ClearExceptionRules).await
}

#[tauri::command]
pub fn get_exception_rules(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<Vec<ExceptionRule>, String> {
    let rules_arc = state
        .session_manager
        .get_slave_exception_rules(&session_id)
        .ok_or_else(|| "Slave 未在监听".to_string())?;

    let rules = rules_arc.read().unwrap();
    Ok(rules
        .iter()
        .map(|(&(area, address), behavior)| ExceptionRule {
            area,
            address,
            behavior: behavior.clone(),
        })
        .collect())
}
