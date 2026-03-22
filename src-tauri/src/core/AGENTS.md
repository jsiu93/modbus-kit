# core/
> L2 | 父级: src-tauri/src/AGENTS.md

## 成员清单
mod.rs: 模块入口，导出所有子模块
error.rs: AppError 枚举（NotFound/Config/Timeout/Io/Polling/Internal），统一错误类型
frame.rs: RawFrame 结构体，TX/RX/Error 构造器，hex PDU 生成
format.rs: 多寄存器格式化（U16/I16/U32/I32/F32/Hex/Binary/Ascii），4 种字节序组合，13 单元测试
protocol.rs: Modbus 协议常量与类型（FunctionCode/ExceptionCode/Request/Response）
register.rs: RegisterBank 数据结构（holding/input/coils/discrete）

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
