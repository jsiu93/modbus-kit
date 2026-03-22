# Modbus Kit - macOS Modbus TCP/RTU Master + Slave 调试工作台
Rust + Tauri 2 + React 19 + TypeScript 5 + Zustand 5 + Tailwind CSS 3

<directory>
src-tauri/ - Rust 后端 (7子模块: core, session, bridge, serial, transport, polling, project)
src/ - React 前端 (7子模块: app, features, store, hooks, lib, types, styles)
docs/ - 产品文档
</directory>

<config>
package.json - 前端依赖与脚本
src-tauri/Cargo.toml - Rust 依赖
src-tauri/tauri.conf.json - Tauri 窗口与打包配置
tailwind.config.js - Tailwind 主题扩展（工业配色）
tsconfig.json - TypeScript 编译配置
vite.config.ts - Vite 开发服务器配置
</config>

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
