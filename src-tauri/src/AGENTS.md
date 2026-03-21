# src-tauri/src/
> L2 | 父级: /AGENTS.md

## 成员清单
core/: Modbus 协议层，纯 Rust，零 Tauri 依赖
session/: 会话生命周期管理，创建/查询/销毁会话
bridge/: Tauri 胶水层，commands + state + events
serial/: macOS 串口封装（Phase 1 空壳）
project/: 工程文件持久化
lib.rs: crate 根入口，注册模块/命令/状态
main.rs: 二进制入口

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
