/**
 * [INPUT]: 依赖 types/session, lib/tauri-api, store/sessions
 * [OUTPUT]: 对外提供 MasterToolbar 组件
 * [POS]: features/master 的控制栏，连接/轮询/停止按钮，状态驱动
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState } from "react";
import type { SessionMeta, PollDefinition } from "../../types/session";
import { api } from "../../lib/tauri-api";

interface Props {
  session: SessionMeta;
  onWrite: () => void;
}

export function MasterToolbar({ session, onWrite }: Props) {
  const [loading, setLoading] = useState(false);

  const isIdle = session.status === "Idle" || session.status === "Disconnected" || session.status === "Error";
  const isConnected = session.status === "Connected";
  const isPolling = session.status === "Polling";
  const isConnecting = session.status === "Connecting";

  const handleConnect = async () => {
    setLoading(true);
    try {
      await api.connectSession(session.id);
    } catch (e) {
      console.error("连接失败:", e);
    }
    setLoading(false);
  };

  const handleDisconnect = async () => {
    try {
      await api.disconnectSession(session.id);
    } catch (e) {
      console.error("断开失败:", e);
    }
  };

  const handleStartPoll = async () => {
    // 默认轮询：FC03 从地址 0 读 100 个保持寄存器，500ms 间隔
    const defs: PollDefinition[] = [{
      function_code: 3,
      start_address: 0,
      quantity: 100,
      interval_ms: 500,
      enabled: true,
    }];
    try {
      await api.startPolling(session.id, defs);
    } catch (e) {
      console.error("启动轮询失败:", e);
    }
  };

  const handleStopPoll = async () => {
    try {
      await api.stopPolling(session.id);
    } catch (e) {
      console.error("停止轮询失败:", e);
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
        {session.transport === "Tcp" ? "TCP" : "RTU"} · Unit {session.transport === "Tcp" ? "1" : "1"}
      </span>

      <div style={{ flex: 1 }} />

      <StatusBadge status={session.status} />

      {isIdle && (
        <button style={toolBtnStyle} onClick={handleConnect} disabled={loading || isConnecting}>
          {loading ? "连接中..." : "连接"}
        </button>
      )}

      {isConnected && (
        <>
          <button style={toolBtnStyle} onClick={handleStartPoll}>轮询</button>
          <button style={toolBtnStyle} onClick={onWrite}>写入</button>
          <button style={{ ...toolBtnStyle, color: "var(--accent-amber)" }} onClick={handleDisconnect}>断开</button>
        </>
      )}

      {isPolling && (
        <>
          <button style={{ ...toolBtnStyle, color: "var(--accent-amber)" }} onClick={handleStopPoll}>停止</button>
          <button style={toolBtnStyle} onClick={onWrite}>写入</button>
          <button style={{ ...toolBtnStyle, color: "var(--accent-red)" }} onClick={handleDisconnect}>断开</button>
        </>
      )}

      {isConnecting && (
        <button style={toolBtnStyle} disabled>连接中...</button>
      )}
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

const toolBtnStyle: React.CSSProperties = {
  padding: "4px 12px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-secondary)",
  cursor: "pointer",
  fontSize: 11,
};
