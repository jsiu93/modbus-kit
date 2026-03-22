/**
 * [INPUT]: 依赖 types/session, lib/tauri-api, store/sessions
 * [OUTPUT]: 对外提供 FormatSwitcher 组件
 * [POS]: features/register 的格式切换器，DisplayFormat + ByteOrder 下拉
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import type { SessionMeta, DisplayFormat, ByteOrder } from "../../types/session";
import { api } from "../../lib/tauri-api";
import { useSessionStore } from "../../store/sessions";

const FORMATS: DisplayFormat[] = [
  "Hex", "U16", "I16", "U32", "I32", "F32", "Binary", "Ascii",
];

const BYTE_ORDERS: { value: ByteOrder; label: string }[] = [
  { value: "BigEndian", label: "AB CD" },
  { value: "LittleEndian", label: "CD AB" },
  { value: "WordSwap", label: "BA DC" },
  { value: "ByteSwap", label: "DC BA" },
];

interface Props {
  session: SessionMeta;
}

export function FormatSwitcher({ session }: Props) {
  const updateMeta = useSessionStore((s) => s.updateMeta);

  const handleFormat = async (format: DisplayFormat) => {
    try {
      const meta = await api.updateDisplayFormat(session.id, format, session.byte_order);
      updateMeta(meta);
    } catch (e) {
      console.error("格式切换失败:", e);
    }
  };

  const handleByteOrder = async (order: ByteOrder) => {
    try {
      const meta = await api.updateDisplayFormat(session.id, session.display_format, order);
      updateMeta(meta);
    } catch (e) {
      console.error("字节序切换失败:", e);
    }
  };

  return (
    <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
      <select
        value={session.display_format}
        onChange={(e) => handleFormat(e.target.value as DisplayFormat)}
        style={selectStyle}
      >
        {FORMATS.map((f) => (
          <option key={f} value={f}>{f}</option>
        ))}
      </select>

      <select
        value={session.byte_order}
        onChange={(e) => handleByteOrder(e.target.value as ByteOrder)}
        style={selectStyle}
      >
        {BYTE_ORDERS.map((o) => (
          <option key={o.value} value={o.value}>{o.label}</option>
        ))}
      </select>
    </div>
  );
}

const selectStyle: React.CSSProperties = {
  padding: "3px 6px",
  background: "var(--bg-elevated)",
  border: "1px solid var(--panel-border)",
  borderRadius: 3,
  color: "var(--text-secondary)",
  fontSize: 11,
  outline: "none",
  cursor: "pointer",
};
