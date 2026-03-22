/**
 * [INPUT]: 依赖 store/logs, store/sessions
 * [OUTPUT]: 对外提供 FrameLogPanel 组件
 * [POS]: features/log 的原始帧日志面板，底部面板核心内容，支持暂停/恢复
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useLogStore } from "../../store/logs";
import { useSessionStore } from "../../store/sessions";
import type { RawFrame } from "../../types/log";

export function FrameLogPanel() {
  const activeId = useSessionStore((s) => s.activeSessionId);
  const entries = useLogStore((s) => s.entries);
  const paused = useLogStore((s) => s.paused);
  const clear = useLogStore((s) => s.clear);
  const togglePause = useLogStore((s) => s.togglePause);

  const frames: RawFrame[] = activeId
    ? entries.get(activeId) ?? []
    : [];

  const isPaused = activeId ? paused.has(activeId) : false;

  return (
    <div className="panel" style={{ height: "100%", width: "100%" }}>
      <div className="panel-header">
        <span style={{ flex: 1 }}>
          报文日志 {frames.length > 0 && `(${frames.length})`}
          {isPaused && <span style={{ color: "var(--accent-amber)", marginLeft: 6, fontSize: 10 }}>已暂停</span>}
        </span>
        {activeId && (
          <div style={{ display: "flex", gap: 4 }}>
            <button
              onClick={() => togglePause(activeId)}
              style={headerBtnStyle}
            >
              {isPaused ? "恢复" : "暂停"}
            </button>
            <button
              onClick={() => clear(activeId)}
              style={headerBtnStyle}
            >
              清除
            </button>
          </div>
        )}
      </div>
      <div
        style={{
          flex: 1,
          overflow: "auto",
          fontFamily: "var(--font-mono, monospace)",
          fontSize: 11,
          padding: "4px 0",
        }}
      >
        {frames.length === 0 ? (
          <div
            style={{
              padding: "16px 12px",
              color: "var(--text-muted)",
              textAlign: "center",
            }}
          >
            {activeId ? "等待通信数据..." : "请选择一个会话"}
          </div>
        ) : (
          frames.map((f) => (
            <div
              key={f.seq}
              style={{
                padding: "2px 12px",
                display: "flex",
                gap: 12,
                color: f.is_error
                  ? "var(--accent-red)"
                  : "var(--text-primary)",
                background: f.is_error
                  ? "rgba(248, 81, 73, 0.05)"
                  : "transparent",
              }}
            >
              <span style={{ color: "var(--text-muted)", flexShrink: 0 }}>
                {f.timestamp.slice(11, 23)}
              </span>
              <span
                style={{
                  color:
                    f.direction === "Tx"
                      ? "var(--accent-blue)"
                      : "var(--accent-green)",
                  fontWeight: 600,
                  flexShrink: 0,
                  width: 20,
                }}
              >
                {f.direction === "Tx" ? "TX" : "RX"}
              </span>
              <span style={{ fontFamily: "monospace" }}>{f.hex_data}</span>
              {f.summary && (
                <span style={{ color: "var(--text-secondary)" }}>
                  {f.summary}
                </span>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}

const headerBtnStyle: React.CSSProperties = {
  background: "none",
  border: "1px solid var(--panel-border)",
  color: "var(--text-secondary)",
  borderRadius: 3,
  padding: "1px 8px",
  cursor: "pointer",
  fontSize: 10,
};
