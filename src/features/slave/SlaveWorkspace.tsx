/**
 * [INPUT]: 依赖 features/register/RegisterGrid
 * [OUTPUT]: 对外提供 SlaveWorkspace 组件
 * [POS]: features/slave 的主工作区，Slave 会话的中央内容区
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { RegisterGrid } from "../register/RegisterGrid";
import type { SessionMeta } from "../../types/session";

interface Props {
  session: SessionMeta;
}

// Phase 1: Slave 模拟数据
const MOCK_SLAVE_REGISTERS = Array.from({ length: 100 }, () => 0);

export function SlaveWorkspace({ session }: Props) {
  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%", gap: 1 }}>
      {/* 顶部工具栏 */}
      <div
        style={{
          padding: "6px 12px",
          background: "var(--panel-header)",
          borderBottom: "1px solid var(--panel-border)",
          display: "flex",
          alignItems: "center",
          gap: 12,
          fontSize: 12,
          flexShrink: 0,
        }}
      >
        <span style={{ fontWeight: 600 }}>{session.name}</span>
        <span style={{ color: "var(--text-muted)" }}>|</span>
        <span style={{ color: "var(--text-secondary)", fontSize: 11 }}>
          {session.transport === "Tcp" ? "TCP" : "RTU"} Slave
        </span>
        <div style={{ flex: 1 }} />
        <span
          style={{
            fontSize: 10,
            padding: "2px 8px",
            borderRadius: 3,
            background: "var(--bg-elevated)",
            border: "1px solid var(--panel-border)",
            color: "var(--text-secondary)",
            fontWeight: 600,
          }}
        >
          {session.status}
        </span>
        <button
          style={{
            padding: "4px 12px",
            background: "var(--bg-elevated)",
            border: "1px solid var(--panel-border)",
            borderRadius: 3,
            color: "var(--text-secondary)",
            cursor: "pointer",
            fontSize: 11,
          }}
        >
          启动监听
        </button>
      </div>

      {/* 寄存器编辑表格 */}
      <RegisterGrid
        registers={MOCK_SLAVE_REGISTERS}
        startAddress={0}
        format={session.display_format}
      />
    </div>
  );
}
