/**
 * [OUTPUT]: 对外提供 Tauri 应用入口 run()
 * [POS]: crate 根入口，注册模块、命令、状态
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

mod bridge;
mod core;
mod project;
mod serial;
mod session;

use bridge::commands::*;
use bridge::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            create_session,
            list_sessions,
            get_session,
            remove_session,
            get_registers,
            list_serial_ports,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
