# features/slave/
> L2 | 父级: src/AGENTS.md

## 成员清单
SlaveWorkspace.tsx: Slave 会话主工作区，组装 SlaveToolbar + SlaveRegisterEditor + ExceptionRulePanel
SlaveToolbar.tsx: 状态驱动按钮组（启动/停止监听），StatusBadge 状态指示器
SlaveRegisterEditor.tsx: 四区 Tab 切换（Coils/Discrete/Holding/Input）+ 寄存器编辑栏 + 线圈点击切换
ExceptionRulePanel.tsx: 异常规则配置面板，增删改查 ExceptionBehavior（IllegalFunction/Address/Value/Timeout）

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
