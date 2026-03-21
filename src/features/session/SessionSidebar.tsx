/**
 * [INPUT]: 依赖 store/sessions, store/ui
 * [INPUT]: 依赖 lib/tauri-api
 * [OUTPUT]: 对外提供 SessionSidebar 组件
 * [POS]: features/session 的左侧导航栏，会话列表和新建入口
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useSessionStore } from "../../store/sessions";
import { useUIStore } from "../../store/ui";
import type { SessionMeta } from "../../types/session";

/** 状态指示灯颜色映射 */
function statusColor(status: SessionMeta["status"]): string {
  const map: Record<string, string> = {
    Idle: "var(--text-muted)",
    Connecting: "var(--accent-amber)",
    Connected: "var(--accent-green)",
    Polling: "var(--accent-green)",
    Disconnected: "var(--text-muted)",
    Error: "var(--accent-red)",
  };
  return map[status] ?? "var(--text-muted)";
}

export function SessionSidebar() {
  const sessions = useSessionStore((s) => s.sessions);
  const activeId = useSessionStore((s) => s.activeSessionId);
  const setActive = useSessionStore((s) => s.setActive);
  const toggleDialog = useUIStore((s) => s.toggleNewSessionDialog);

  const list = Array.from(sessions.values());

  return (
    <div className="panel" style={{ height: "100%", width: "100%" }}>
      <div className="panel-header">
        <span style={{ flex: 1 }}>会话</span>
        <button
          onClick={toggleDialog}
          style={{
            background: "var(--accent-blue)",
            color: "#fff",
            border: "none",
            borderRadius: 3,
            padding: "2px 8px",
            cursor: "pointer",
            fontSize: 11,
            fontWeight: 600,
          }}
        >
          + 新建
        </button>
      </div>
      <div style={{ flex: 1, overflowY: "auto", padding: "4px 0" }}>
        {list.length === 0 && (
          <div
            style={{
              padding: "24px 12px",
              color: "var(--text-muted)",
              textAlign: "center",
              fontSize: 12,
            }}
          >
            暂无会话
            <br />
            点击上方「+ 新建」开始
          </div>
        )}
        {list.map((s) => (
          <div
            key={s.id}
            onClick={() => setActive(s.id)}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              background:
                activeId === s.id ? "var(--bg-active)" : "transparent",
              borderLeft:
                activeId === s.id
                  ? "2px solid var(--accent-blue)"
                  : "2px solid transparent",
              display: "flex",
              alignItems: "center",
              gap: 8,
            }}
          >
            {/* 状态指示灯 */}
            <div
              style={{
                width: 6,
                height: 6,
                borderRadius: "50%",
                background: statusColor(s.status),
                flexShrink: 0,
              }}
            />
            <div style={{ flex: 1, minWidth: 0 }}>
              <div
                style={{
                  fontSize: 12,
                  fontWeight: 500,
                  color: "var(--text-primary)",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                }}
              >
                {s.name}
              </div>
              <div
                style={{
                  fontSize: 10,
                  color: "var(--text-secondary)",
                  marginTop: 1,
                }}
              >
                {s.role} · {s.transport}
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
