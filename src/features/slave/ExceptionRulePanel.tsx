/**
 * [INPUT]: 依赖 lib/tauri-api, types/session, types/register
 * [OUTPUT]: 对外提供 ExceptionRulePanel 组件
 * [POS]: features/slave 的异常规则配置面板，管理 Slave 异常响应模拟
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri-api";
import type { ExceptionBehavior, ExceptionRule } from "../../types/session";
import type { DataArea } from "../../types/register";

interface Props {
  sessionId: string;
  isListening: boolean;
}

const AREAS: { value: DataArea; label: string }[] = [
  { value: "Coils", label: "Coils" },
  { value: "DiscreteInputs", label: "Discrete" },
  { value: "HoldingRegisters", label: "Holding" },
  { value: "InputRegisters", label: "Input" },
];

const BEHAVIORS: { value: string; label: string }[] = [
  { value: "IllegalFunction", label: "Illegal Function" },
  { value: "IllegalDataAddress", label: "Illegal Address" },
  { value: "IllegalDataValue", label: "Illegal Value" },
  { value: "Timeout", label: "Timeout" },
];

export function ExceptionRulePanel({ sessionId, isListening }: Props) {
  const [rules, setRules] = useState<ExceptionRule[]>([]);
  const [area, setArea] = useState<DataArea>("HoldingRegisters");
  const [address, setAddress] = useState("0");
  const [behavior, setBehavior] = useState("IllegalFunction");
  const [timeoutMs, setTimeoutMs] = useState("3000");

  const loadRules = useCallback(async () => {
    if (!isListening) return;
    try {
      setRules(await api.getExceptionRules(sessionId));
    } catch {
      setRules([]);
    }
  }, [sessionId, isListening]);

  useEffect(() => { loadRules(); }, [loadRules]);

  const buildBehavior = (): ExceptionBehavior => {
    if (behavior === "Timeout") return { Timeout: { ms: parseInt(timeoutMs, 10) || 3000 } };
    return behavior as ExceptionBehavior;
  };

  const handleAdd = async () => {
    const addr = parseInt(address, 10);
    if (isNaN(addr) || addr < 0) return;
    try {
      await api.setExceptionRule(sessionId, area, addr, buildBehavior());
      await loadRules();
    } catch (e) {
      console.error("设置异常规则失败:", e);
    }
  };

  const handleRemove = async (rule: ExceptionRule) => {
    try {
      await api.setExceptionRule(sessionId, rule.area, rule.address, "Normal");
      await loadRules();
    } catch (e) {
      console.error("移除异常规则失败:", e);
    }
  };

  const handleClearAll = async () => {
    try {
      await api.clearExceptionRules(sessionId);
      setRules([]);
    } catch (e) {
      console.error("清空异常规则失败:", e);
    }
  };

  const formatBehavior = (b: ExceptionBehavior): string => {
    if (typeof b === "string") return b;
    if ("Timeout" in b) return `Timeout ${b.Timeout.ms}ms`;
    return "Unknown";
  };

  if (!isListening) {
    return (
      <div style={{
        display: "flex",
        flexDirection: "column",
        height: "100%",
        background: "var(--panel-bg)",
        borderLeft: "1px solid var(--panel-border)",
      }}>
        <div style={headerStyle}>异常规则</div>
        <div style={{
          flex: 1,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          color: "var(--text-muted)",
          fontSize: 11,
        }}>
          启动监听后可配置
        </div>
      </div>
    );
  }

  return (
    <div style={{
      display: "flex",
      flexDirection: "column",
      height: "100%",
      background: "var(--panel-bg)",
      borderLeft: "1px solid var(--panel-border)",
    }}>
      {/* 标题栏 */}
      <div style={headerStyle}>
        <span>异常规则</span>
        <div style={{ flex: 1 }} />
        {rules.length > 0 && (
          <button style={linkBtnStyle} onClick={handleClearAll}>清空</button>
        )}
      </div>

      {/* 规则列表 */}
      <div style={{ flex: 1, overflow: "auto", padding: "4px 0" }}>
        {rules.length === 0 && (
          <div style={{ padding: "16px 12px", color: "var(--text-muted)", fontSize: 11, textAlign: "center" }}>
            无异常规则
          </div>
        )}
        {rules.map((rule, i) => (
          <div key={i} style={{
            padding: "4px 12px",
            display: "flex",
            alignItems: "center",
            gap: 6,
            fontSize: 11,
            borderBottom: "1px solid var(--grid-border)",
          }}>
            <span style={{ color: "var(--text-muted)", width: 52, flexShrink: 0 }}>
              {AREAS.find((a) => a.value === rule.area)?.label}
            </span>
            <span style={{ color: "var(--text-primary)", fontFamily: "var(--font-mono, monospace)" }}>
              @{rule.address}
            </span>
            <span style={{ color: "var(--accent-red)", flex: 1 }}>
              {formatBehavior(rule.behavior)}
            </span>
            <button style={linkBtnStyle} onClick={() => handleRemove(rule)}>×</button>
          </div>
        ))}
      </div>

      {/* 添加表单 */}
      <div style={{
        padding: "8px",
        borderTop: "1px solid var(--panel-border)",
        display: "flex",
        flexDirection: "column",
        gap: 6,
        flexShrink: 0,
      }}>
        <div style={{ display: "flex", gap: 4 }}>
          <select value={area} onChange={(e) => setArea(e.target.value as DataArea)} style={selectStyle}>
            {AREAS.map((a) => <option key={a.value} value={a.value}>{a.label}</option>)}
          </select>
          <input
            type="number"
            min={0}
            placeholder="地址"
            value={address}
            onChange={(e) => setAddress(e.target.value)}
            style={{ ...inputStyle, width: 60 }}
          />
        </div>
        <div style={{ display: "flex", gap: 4 }}>
          <select value={behavior} onChange={(e) => setBehavior(e.target.value)} style={{ ...selectStyle, flex: 1 }}>
            {BEHAVIORS.map((b) => <option key={b.value} value={b.value}>{b.label}</option>)}
          </select>
          {behavior === "Timeout" && (
            <input
              type="number"
              min={100}
              placeholder="ms"
              value={timeoutMs}
              onChange={(e) => setTimeoutMs(e.target.value)}
              style={{ ...inputStyle, width: 60 }}
            />
          )}
        </div>
        <button onClick={handleAdd} style={addBtnStyle}>+ 添加规则</button>
      </div>
    </div>
  );
}

const headerStyle: React.CSSProperties = {
  padding: "6px 12px",
  background: "var(--panel-header)",
  borderBottom: "1px solid var(--panel-border)",
  fontSize: 11,
  fontWeight: 600,
  color: "var(--text-secondary)",
  display: "flex",
  alignItems: "center",
  flexShrink: 0,
};

const inputStyle: React.CSSProperties = {
  padding: "3px 6px",
  background: "var(--bg-base)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-primary)",
  fontSize: 11,
  outline: "none",
};

const selectStyle: React.CSSProperties = {
  ...inputStyle,
  cursor: "pointer",
};

const linkBtnStyle: React.CSSProperties = {
  background: "none",
  border: "none",
  color: "var(--text-muted)",
  cursor: "pointer",
  fontSize: 11,
  padding: "0 4px",
};

const addBtnStyle: React.CSSProperties = {
  padding: "4px 8px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-secondary)",
  cursor: "pointer",
  fontSize: 11,
};
