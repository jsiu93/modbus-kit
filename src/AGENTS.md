# src/
> L2 | 父级: /AGENTS.md

## 成员清单
app/: 应用根组件和三栏布局骨架
features/session/: 会话侧边栏和新建弹窗
features/master/: Master 会话工作区
features/slave/: Slave 会话工作区
features/register/: 寄存器表格（Master/Slave 共用）
features/log/: 原始帧日志面板
features/project/: 欢迎页和工程管理
store/: Zustand 状态切片（sessions, registers, logs, project, ui）
hooks/: React hooks（useTauriEvent, useSession）
lib/: 工具函数（tauri-api 封装, formatters）
types/: TypeScript 类型定义（session, register, log）
styles/: 全局 CSS 和主题变量
main.tsx: 前端入口

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
