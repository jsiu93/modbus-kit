/**
 * [INPUT]: 依赖 store/ui, store/sessions, lib/tauri-api
 * [OUTPUT]: 对外提供 NewSessionDialog 组件
 * [POS]: features/session 的新建会话弹窗
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState } from "react";
import { useUIStore } from "../../store/ui";
import { useSessionStore } from "../../store/sessions";
import { api } from "../../lib/tauri-api";
import type {
  SessionRole,
  TransportType,
  CreateSessionRequest,
} from "../../types/session";

const PRESETS: { role: SessionRole; transport: TransportType; label: string }[] = [
  { role: "Master", transport: "Tcp", label: "TCP Master" },
  { role: "Master", transport: "Rtu", label: "RTU Master" },
  { role: "Slave", transport: "Tcp", label: "TCP Slave" },
  { role: "Slave", transport: "Rtu", label: "RTU Slave" },
];

export function NewSessionDialog() {
  const show = useUIStore((s) => s.showNewSessionDialog);
  const toggle = useUIStore((s) => s.toggleNewSessionDialog);
  const addSession = useSessionStore((s) => s.addSession);
  const [selected, setSelected] = useState(0);
  const [name, setName] = useState("");

  if (!show) return null;

  const preset = PRESETS[selected];

  const handleCreate = async () => {
    const sessionName = name.trim() || `${preset.label} #${Date.now() % 10000}`;

    const config: CreateSessionRequest["config"] =
      preset.transport === "Tcp"
        ? {
            transport: "Tcp",
            host: "127.0.0.1",
            port: 502,
            unit_id: 1,
            timeout_ms: 1000,
          }
        : {
            transport: "Rtu",
            port_name: "/dev/cu.usbserial-110",
            baud_rate: 9600,
            data_bits: 8,
            stop_bits: 1,
            parity: "None",
            unit_id: 1,
            timeout_ms: 1000,
          };

    const request: CreateSessionRequest = {
      name: sessionName,
      role: preset.role,
      config,
    };

    const meta = await api.createSession(request);
    addSession(meta);
    setName("");
    toggle();
  };

  return (
    <div
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(0,0,0,0.6)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 100,
      }}
      onClick={toggle}
    >
      <div
        className="panel"
        onClick={(e) => e.stopPropagation()}
        style={{ width: 400, padding: 0 }}
      >
        <div className="panel-header">新建会话</div>
        <div style={{ padding: 16, display: "flex", flexDirection: "column", gap: 12 }}>
          {/* 类型选择 */}
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
            {PRESETS.map((p, i) => (
              <button
                key={p.label}
                onClick={() => setSelected(i)}
                style={{
                  padding: "10px 12px",
                  background: i === selected ? "var(--bg-active)" : "var(--bg-elevated)",
                  border: i === selected
                    ? "1px solid var(--accent-blue)"
                    : "1px solid var(--panel-border)",
                  borderRadius: 4,
                  color: "var(--text-primary)",
                  cursor: "pointer",
                  fontSize: 12,
                  fontWeight: i === selected ? 600 : 400,
                  textAlign: "left",
                }}
              >
                <div>{p.label}</div>
                <div style={{ fontSize: 10, color: "var(--text-secondary)", marginTop: 2 }}>
                  {p.role} · {p.transport}
                </div>
              </button>
            ))}
          </div>

          {/* 名称 */}
          <input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="会话名称（可选）"
            style={{
              padding: "8px 10px",
              background: "var(--bg-elevated)",
              border: "1px solid var(--panel-border)",
              borderRadius: 4,
              color: "var(--text-primary)",
              fontSize: 12,
              outline: "none",
            }}
          />

          {/* 操作按钮 */}
          <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
            <button
              onClick={toggle}
              style={{
                padding: "6px 16px",
                background: "var(--bg-elevated)",
                border: "1px solid var(--panel-border)",
                borderRadius: 4,
                color: "var(--text-secondary)",
                cursor: "pointer",
                fontSize: 12,
              }}
            >
              取消
            </button>
            <button
              onClick={handleCreate}
              style={{
                padding: "6px 16px",
                background: "var(--accent-blue)",
                border: "none",
                borderRadius: 4,
                color: "#fff",
                cursor: "pointer",
                fontSize: 12,
                fontWeight: 600,
              }}
            >
              创建
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
