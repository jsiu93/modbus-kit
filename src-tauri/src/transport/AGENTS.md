# transport/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，导出 tcp/rtu 子模块
tcp.rs: TCP 连接，tokio-modbus tcp::connect_slave 封装，返回 Context
rtu.rs: RTU 连接，tokio-serial + tokio-modbus rtu::attach_slave，data_bits/stop_bits/parity 转换

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
