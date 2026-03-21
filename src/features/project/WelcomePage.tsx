/**
 * [OUTPUT]: 对外提供 WelcomePage 组件
 * [POS]: features/project 的启动欢迎页，无活动会话时显示
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useUIStore } from "../../store/ui";

export function WelcomePage() {
  const toggle = useUIStore((s) => s.toggleNewSessionDialog);

  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        height: "100%",
        gap: 16,
        color: "var(--text-muted)",
      }}
    >
      <div style={{ fontSize: 32, fontWeight: 700, letterSpacing: "-0.02em" }}>
        Modbus Kit
      </div>
      <div style={{ fontSize: 13, color: "var(--text-secondary)" }}>
        macOS Modbus TCP/RTU 调试工作台
      </div>
      <div style={{ marginTop: 16, display: "flex", gap: 12 }}>
        <button
          onClick={toggle}
          style={{
            padding: "8px 20px",
            background: "var(--accent-blue)",
            border: "none",
            borderRadius: 4,
            color: "#fff",
            cursor: "pointer",
            fontSize: 13,
            fontWeight: 600,
          }}
        >
          新建会话
        </button>
        <button
          style={{
            padding: "8px 20px",
            background: "var(--bg-elevated)",
            border: "1px solid var(--panel-border)",
            borderRadius: 4,
            color: "var(--text-secondary)",
            cursor: "pointer",
            fontSize: 13,
          }}
        >
          打开项目
        </button>
      </div>
    </div>
  );
}
