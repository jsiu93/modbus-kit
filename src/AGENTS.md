# src/
> L2 | 父级: /AGENTS.md

## 成员清单
app/: 应用根组件和三栏布局骨架
features/session/: 会话侧边栏、新建弹窗、连接配置表单
features/master/: Master 会话工作区（MasterToolbar 状态驱动按钮组）
features/slave/: Slave 会话工作区（SlaveToolbar/SlaveRegisterEditor/ExceptionRulePanel 四区编辑+异常模拟）
features/register/: 寄存器表格虚拟滚动、格式切换器、写入弹窗
features/log/: 原始帧日志面板（暂停/恢复/清除）
features/project/: 欢迎页和工程管理
store/: Zustand 状态切片（sessions, registers, logs, project, ui）
hooks/: React hooks（useTauriEvent, useSessionEvents）
lib/: 工具函数（tauri-api 24 命令封装, formatters 多格式多字节序）
types/: TypeScript 类型定义（session, register, log, events）
styles/: 全局 CSS 和主题变量
main.tsx: 前端入口

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
