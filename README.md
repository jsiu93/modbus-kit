# Modbus Kit

macOS 原生 Modbus 调试工具，支持主站轮询与从站模拟。

支持 **Master（主站）** 和 **Slave（从站）** 双模式，TCP 与 RTU 双协议，多会话并行工作。

**Tech Stack**: Tauri 2 + React 19 + TypeScript + Rust + tokio-modbus

## Features

### Master 模式

- TCP / RTU 连接，支持自定义主机、端口、串口参数（波特率、数据位、停止位、校验位）
- 读取线圈 (FC01)、离散输入 (FC02)、保持寄存器 (FC03)、输入寄存器 (FC04)
- 写入单个/多个线圈与寄存器 (FC05, FC06, FC15, FC16)
- 周期轮询调度器，指数退避容错
- 13 种数据格式 × 4 种字节序实时切换（U16 / I16 / U32 / I32 / F32 / Hex / Binary / ASCII ...）
- 原始帧日志（时间戳、功能码、载荷、CRC）

### Slave 模式

- TCP / RTU 监听，模拟 Modbus 从设备
- 四区域虚拟寄存器组（线圈、离散输入、保持寄存器、输入寄存器）
- 实时编辑寄存器值
- 异常行为规则引擎（IllegalFunction / IllegalDataAddress / IllegalDataValue / Timeout）
- 完整收发帧日志

### 通用能力

- 多会话并行，Master + Slave 同机自测
- 会话侧边栏快速切换
- 项目保存/加载
- 虚拟滚动寄存器表格，大数据量流畅渲染
- 150ms 批量事件聚合，减少前端重绘

## Architecture

```
src/                         React 前端
├── app/                     根组件 + 三栏布局
├── features/                功能模块（session / master / slave / register / log）
├── store/                   Zustand 状态切片（sessions / registers / logs / ui）
├── hooks/                   Tauri 事件监听 hooks
├── lib/                     Tauri 命令封装 + 寄存器格式化
└── types/                   TypeScript 类型定义

src-tauri/src/               Rust 后端
├── core/                    Modbus 协议层（纯 Rust，零框架依赖）
├── session/                 会话生命周期（Manager / MasterTask / SlaveTask）
├── transport/               连接抽象（TCP / RTU）
├── polling/                 轮询调度器（指数退避）
├── bridge/                  Tauri FFI 胶水层（24 个命令 + 批量事件发射器）
├── serial/                  串口枚举
└── project/                 项目持久化
```

## Getting Started

### Prerequisites

- macOS 10.15+
- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/) 18+
- Xcode Command Line Tools (`xcode-select --install`)

### Development

```bash
# 安装前端依赖
npm install

# 启动开发模式（Vite HMR + Rust 热编译）
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`，包含 `.app` 和 `.dmg`。

支持 Apple Silicon (aarch64) 和 Intel (x86_64)。

## IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## License

MIT
