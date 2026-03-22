/**
 * [INPUT]: 依赖 types/session, lib/tauri-api
 * [OUTPUT]: 对外提供 SlaveToolbar 组件
 * [POS]: features/slave 的控制栏，启动/停止监听按钮，状态驱动
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState } from "react";
import type { SessionMeta } from "../../types/session";
import { api } from "../../lib/tauri-api";

interface Props {
  session: SessionMeta;
}

export function SlaveToolbar({ session }: Props) {
  const [loading, setLoading] = useState(false);

  const canStart = ["Idle", "Disconnected", "Error"].includes(session.status);
  const isListening = session.status === "Listening";

  const handleStart = async () => {
    setLoading(true);
    try {
      await api.startSlave(session.id);
    } catch (e) {
      console.error("启动监听失败:", e);
    }
    setLoading(false);
  };

  const handleStop = async () => {
    try {
      await api.stopSlave(session.id);
    } catch (e) {
      console.error("停止监听失败:", e);
    }
  };

  return (
    <div style={{
      padding: "6px 12px",
      background: "var(--panel-header)",
      borderBottom: "1px solid var(--panel-border)",
      display: "flex",
      alignItems: "center",
      gap: 12,
      fontSize: 12,
      flexShrink: 0,
    }}>
      <span style={{ fontWeight: 600 }}>{session.name}</span>
      <span style={{ color: "var(--text-muted)" }}>|</span>
      <span style={{ color: "var(--text-secondary)", fontSize: 11 }}>
        {session.transport === "Tcp" ? "TCP" : "RTU"} Slave
      </span>

      <div style={{ flex: 1 }} />

      <StatusBadge status={session.status} />

      {canStart && (
        <button style={btnStyle} onClick={handleStart} disabled={loading}>
          {loading ? "启动中..." : "启动监听"}
        </button>
      )}

      {isListening && (
        <button
          style={{ ...btnStyle, color: "var(--accent-amber)" }}
          onClick={handleStop}
        >
          停止监听
        </button>
      )}
    </div>
  );
}

function StatusBadge({ status }: { status: SessionMeta["status"] }) {
  const colorMap: Record<string, string> = {
    Idle: "var(--text-muted)",
    Listening: "var(--accent-green)",
    Disconnected: "var(--text-muted)",
    Error: "var(--accent-red)",
  };

  return (
    <span style={{
      fontSize: 10,
      padding: "2px 8px",
      borderRadius: 3,
      background: "var(--bg-elevated)",
      border: `1px solid ${colorMap[status] ?? "var(--panel-border)"}`,
      color: colorMap[status] ?? "var(--text-secondary)",
      fontWeight: 600,
    }}>
      {status}
    </span>
  );
}

const btnStyle: React.CSSProperties = {
  padding: "4px 12px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-secondary)",
  cursor: "pointer",
  fontSize: 11,
};
