# src-tauri/src/
> L2 | 父级: /AGENTS.md

## 成员清单
core/: Modbus 协议层，纯 Rust，零 Tauri 依赖（error/frame/format/protocol/register）
session/: 会话生命周期管理，创建/查询/销毁/MasterTask 运行循环
transport/: tokio-modbus 连接抽象，TCP + RTU 统一入口
polling/: 轮询调度器，指数退避，多 PollDefinition 时间片轮转
bridge/: Tauri 胶水层，commands + state + emitter 事件聚合
serial/: macOS 串口枚举（serialport crate 真实实现）
project/: 工程文件持久化
lib.rs: crate 根入口，注册模块/命令/状态，启动 BatchEmitter
main.rs: 二进制入口

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
