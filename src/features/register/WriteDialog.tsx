/**
 * [INPUT]: 依赖 lib/tauri-api, types/session
 * [OUTPUT]: 对外提供 WriteDialog 组件
 * [POS]: features/register 的写入弹窗，支持 FC06 单寄存器 / FC16 多寄存器写入
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState } from "react";
import { api } from "../../lib/tauri-api";

interface Props {
  sessionId: string;
  onClose: () => void;
}

type WriteMode = "single" | "multiple";

export function WriteDialog({ sessionId, onClose }: Props) {
  const [mode, setMode] = useState<WriteMode>("single");
  const [address, setAddress] = useState("0");
  const [value, setValue] = useState("0");
  const [hex, setHex] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const parseValue = (s: string): number => {
    const trimmed = s.trim();
    if (hex || trimmed.startsWith("0x") || trimmed.startsWith("0X")) {
      return parseInt(trimmed.replace(/^0[xX]/, ""), 16);
    }
    return parseInt(trimmed, 10);
  };

  const handleWrite = async () => {
    setError("");
    setLoading(true);
    try {
      const addr = parseValue(address);

      if (mode === "single") {
        const val = parseValue(value);
        if (Number.isNaN(addr) || Number.isNaN(val)) throw new Error("地址或值格式错误");
        await api.writeSingleRegister(sessionId, addr, val & 0xffff);
      } else {
        // 多寄存器：逗号分隔
        const vals = value.split(",").map((s) => {
          const v = parseValue(s);
          if (Number.isNaN(v)) throw new Error(`值格式错误: ${s}`);
          return v & 0xffff;
        });
        if (Number.isNaN(addr)) throw new Error("地址格式错误");
        await api.writeMultipleRegisters(sessionId, addr, vals);
      }
      onClose();
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : String(e));
    }
    setLoading(false);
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
      onClick={onClose}
    >
      <div
        className="panel"
        onClick={(e) => e.stopPropagation()}
        style={{ width: 360, padding: 0 }}
      >
        <div className="panel-header">写入寄存器</div>
        <div style={{ padding: 16, display: "flex", flexDirection: "column", gap: 10 }}>
          {/* 模式切换 */}
          <div style={{ display: "flex", gap: 8 }}>
            <ModeBtn active={mode === "single"} onClick={() => setMode("single")} label="FC06 单寄存器" />
            <ModeBtn active={mode === "multiple"} onClick={() => setMode("multiple")} label="FC16 多寄存器" />
          </div>

          {/* 地址 */}
          <label style={labelStyle}>
            起始地址
            <input
              value={address}
              onChange={(e) => setAddress(e.target.value)}
              placeholder={hex ? "0x0000" : "0"}
              style={inputStyle}
            />
          </label>

          {/* 值 */}
          <label style={labelStyle}>
            {mode === "single" ? "值" : "值（逗号分隔）"}
            <input
              value={value}
              onChange={(e) => setValue(e.target.value)}
              placeholder={mode === "single" ? (hex ? "0xFFFF" : "65535") : "1,2,3"}
              style={inputStyle}
            />
          </label>

          {/* Hex 开关 */}
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 11, color: "var(--text-secondary)", cursor: "pointer" }}>
            <input type="checkbox" checked={hex} onChange={(e) => setHex(e.target.checked)} />
            十六进制输入
          </label>

          {error && (
            <div style={{ fontSize: 11, color: "var(--accent-red)", padding: "4px 0" }}>{error}</div>
          )}

          {/* 操作按钮 */}
          <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
            <button onClick={onClose} style={cancelBtnStyle}>取消</button>
            <button onClick={handleWrite} disabled={loading} style={writeBtnStyle}>
              {loading ? "写入中..." : "写入"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

function ModeBtn({ active, onClick, label }: { active: boolean; onClick: () => void; label: string }) {
  return (
    <button
      onClick={onClick}
      style={{
        flex: 1,
        padding: "6px 0",
        background: active ? "var(--bg-active)" : "var(--bg-elevated)",
        border: active ? "1px solid var(--accent-blue)" : "1px solid var(--panel-border)",
        borderRadius: 3,
        color: active ? "var(--accent-blue)" : "var(--text-secondary)",
        cursor: "pointer",
        fontSize: 11,
        fontWeight: active ? 600 : 400,
      }}
    >
      {label}
    </button>
  );
}

const labelStyle: React.CSSProperties = {
  display: "flex",
  flexDirection: "column",
  gap: 4,
  fontSize: 11,
  color: "var(--text-secondary)",
};

const inputStyle: React.CSSProperties = {
  padding: "6px 10px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-primary)",
  fontFamily: "var(--font-mono, monospace)",
  fontSize: 12,
  outline: "none",
};

const cancelBtnStyle: React.CSSProperties = {
  padding: "6px 16px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 4,
  color: "var(--text-secondary)",
  cursor: "pointer",
  fontSize: 12,
};

const writeBtnStyle: React.CSSProperties = {
  padding: "6px 16px",
  background: "var(--accent-blue)",
  border: "none",
  borderRadius: 4,
  color: "#fff",
  cursor: "pointer",
  fontSize: 12,
  fontWeight: 600,
};
