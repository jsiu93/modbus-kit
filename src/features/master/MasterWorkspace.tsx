/**
 * [INPUT]: 依赖 hooks/useSession, features/register/RegisterGrid
 * [OUTPUT]: 对外提供 MasterWorkspace 组件
 * [POS]: features/master 的主工作区，Master 会话的中央内容区
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { RegisterGrid } from "../register/RegisterGrid";
import type { SessionMeta } from "../../types/session";

interface Props {
  session: SessionMeta;
}

// Phase 1: 模拟 100 个寄存器用于展示
const MOCK_REGISTERS = Array.from({ length: 100 }, () =>
  Math.floor(Math.random() * 0xffff),
);

export function MasterWorkspace({ session }: Props) {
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
          {session.transport === "Tcp" ? "TCP" : "RTU"} · Unit {1}
        </span>
        <div style={{ flex: 1 }} />
        <StatusBadge status={session.status} />
        <button style={toolBtnStyle}>连接</button>
        <button style={toolBtnStyle}>轮询</button>
      </div>

      {/* 寄存器表格 */}
      <RegisterGrid
        registers={MOCK_REGISTERS}
        startAddress={40001}
        format={session.display_format}
      />
    </div>
  );
}

function StatusBadge({ status }: { status: SessionMeta["status"] }) {
  const colorMap: Record<string, string> = {
    Idle: "var(--text-muted)",
    Connecting: "var(--accent-amber)",
    Connected: "var(--accent-green)",
    Polling: "var(--accent-green)",
    Disconnected: "var(--text-muted)",
    Error: "var(--accent-red)",
  };

  return (
    <span
      style={{
        fontSize: 10,
        padding: "2px 8px",
        borderRadius: 3,
        background: "var(--bg-elevated)",
        border: `1px solid ${colorMap[status] ?? "var(--panel-border)"}`,
        color: colorMap[status] ?? "var(--text-secondary)",
        fontWeight: 600,
      }}
    >
      {status}
    </span>
  );
}

const toolBtnStyle: React.CSSProperties = {
  padding: "4px 12px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-secondary)",
  cursor: "pointer",
  fontSize: 11,
};
