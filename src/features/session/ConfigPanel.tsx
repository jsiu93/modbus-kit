/**
 * [INPUT]: 依赖 types/session, lib/tauri-api
 * [OUTPUT]: 对外提供 ConfigPanel 组件
 * [POS]: features/session 的配置表单，TCP/RTU 参数配置，供 NewSessionDialog 嵌入
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState, useEffect } from "react";
import { api } from "../../lib/tauri-api";
import type {
  TransportType,
  TcpConfig,
  RtuConfig,
  SessionConfig,
  SerialPortInfo,
} from "../../types/session";

interface Props {
  transport: TransportType;
  onChange: (config: SessionConfig) => void;
}

const DEFAULT_TCP: TcpConfig = {
  host: "127.0.0.1",
  port: 502,
  unit_id: 1,
  timeout_ms: 1000,
};

const DEFAULT_RTU: RtuConfig = {
  port_name: "",
  baud_rate: 9600,
  data_bits: 8,
  stop_bits: 1,
  parity: "None",
  unit_id: 1,
  timeout_ms: 1000,
};

const BAUD_RATES = [1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200];
const PARITIES = ["None", "Even", "Odd"];

export function ConfigPanel({ transport, onChange }: Props) {
  const [tcp, setTcp] = useState<TcpConfig>(DEFAULT_TCP);
  const [rtu, setRtu] = useState<RtuConfig>(DEFAULT_RTU);
  const [ports, setPorts] = useState<SerialPortInfo[]>([]);

  // 加载串口列表
  useEffect(() => {
    if (transport === "Rtu") {
      api.listSerialPorts().then(setPorts).catch(() => setPorts([]));
    }
  }, [transport]);

  // 自动选择第一个串口
  useEffect(() => {
    if (transport === "Rtu" && ports.length > 0 && !rtu.port_name) {
      updateRtu({ port_name: ports[0].name });
    }
  }, [ports]);

  // 值变更时通知父组件
  useEffect(() => {
    onChange(transport === "Tcp" ? { transport: "Tcp", ...tcp } : { transport: "Rtu", ...rtu });
  }, [transport, tcp, rtu]);

  const updateTcp = (patch: Partial<TcpConfig>) => setTcp((prev) => ({ ...prev, ...patch }));
  const updateRtu = (patch: Partial<RtuConfig>) => setRtu((prev) => ({ ...prev, ...patch }));

  if (transport === "Tcp") {
    return (
      <div style={gridStyle}>
        <Field label="主机">
          <input value={tcp.host} onChange={(e) => updateTcp({ host: e.target.value })} style={inputStyle} />
        </Field>
        <Field label="端口">
          <input type="number" value={tcp.port} onChange={(e) => updateTcp({ port: Number(e.target.value) })} style={inputStyle} />
        </Field>
        <Field label="Unit ID">
          <input type="number" value={tcp.unit_id} onChange={(e) => updateTcp({ unit_id: Number(e.target.value) })} style={inputStyle} />
        </Field>
        <Field label="超时(ms)">
          <input type="number" value={tcp.timeout_ms} onChange={(e) => updateTcp({ timeout_ms: Number(e.target.value) })} style={inputStyle} />
        </Field>
      </div>
    );
  }

  return (
    <div style={gridStyle}>
      <Field label="串口">
        <select value={rtu.port_name} onChange={(e) => updateRtu({ port_name: e.target.value })} style={inputStyle}>
          {ports.length === 0 && <option value="">未检测到串口</option>}
          {ports.map((p) => (
            <option key={p.name} value={p.name}>{p.name} {p.description && `(${p.description})`}</option>
          ))}
        </select>
      </Field>
      <Field label="波特率">
        <select value={rtu.baud_rate} onChange={(e) => updateRtu({ baud_rate: Number(e.target.value) })} style={inputStyle}>
          {BAUD_RATES.map((r) => <option key={r} value={r}>{r}</option>)}
        </select>
      </Field>
      <Field label="数据位">
        <select value={rtu.data_bits} onChange={(e) => updateRtu({ data_bits: Number(e.target.value) })} style={inputStyle}>
          {[7, 8].map((d) => <option key={d} value={d}>{d}</option>)}
        </select>
      </Field>
      <Field label="停止位">
        <select value={rtu.stop_bits} onChange={(e) => updateRtu({ stop_bits: Number(e.target.value) })} style={inputStyle}>
          {[1, 2].map((s) => <option key={s} value={s}>{s}</option>)}
        </select>
      </Field>
      <Field label="校验">
        <select value={rtu.parity} onChange={(e) => updateRtu({ parity: e.target.value })} style={inputStyle}>
          {PARITIES.map((p) => <option key={p} value={p}>{p}</option>)}
        </select>
      </Field>
      <Field label="Unit ID">
        <input type="number" value={rtu.unit_id} onChange={(e) => updateRtu({ unit_id: Number(e.target.value) })} style={inputStyle} />
      </Field>
      <Field label="超时(ms)">
        <input type="number" value={rtu.timeout_ms} onChange={(e) => updateRtu({ timeout_ms: Number(e.target.value) })} style={inputStyle} />
      </Field>
    </div>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label style={{ display: "flex", flexDirection: "column", gap: 3, fontSize: 11, color: "var(--text-secondary)" }}>
      {label}
      {children}
    </label>
  );
}

const gridStyle: React.CSSProperties = {
  display: "grid",
  gridTemplateColumns: "1fr 1fr",
  gap: 10,
};

const inputStyle: React.CSSProperties = {
  padding: "6px 8px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-primary)",
  fontSize: 12,
  outline: "none",
};
