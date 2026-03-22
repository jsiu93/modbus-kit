/**
 * [OUTPUT]: 对外提供 Tauri 应用入口 run()
 * [POS]: crate 根入口，注册模块、命令、状态、事件系统
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

mod bridge;
mod core;
mod polling;
mod project;
mod serial;
mod session;
mod transport;

use bridge::commands::*;
use bridge::emitter::BatchEmitter;
use bridge::state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 启动 BatchEmitter 事件聚合 task
            let (emitter, handle) = BatchEmitter::new(app.handle().clone());
            tauri::async_runtime::spawn(emitter.run());
            app.manage(AppState::new(handle));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 会话 CRUD
            create_session,
            list_sessions,
            get_session,
            remove_session,
            get_registers,
            list_serial_ports,
            // 连接管理
            connect_session,
            disconnect_session,
            // 轮询控制
            start_polling,
            stop_polling,
            // 写操作
            write_single_coil,
            write_single_register,
            write_multiple_coils,
            write_multiple_registers,
            // 配置
            update_session_config,
            update_display_format,
            // Slave 监听管理
            start_slave,
            stop_slave,
            // Slave 寄存器操作
            set_slave_register,
            set_slave_registers,
            set_slave_coil,
            // 异常规则
            set_exception_rule,
            clear_exception_rules,
            get_exception_rules,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
