/**
 * [INPUT]: 依赖 hooks/useSession, lib/formatters
 * [OUTPUT]: 对外提供 RegisterGrid 组件
 * [POS]: features/register 的核心表格，Master/Slave 共用的寄存器展示
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { formatRegisterValue } from "../../lib/formatters";
import type { DisplayFormat } from "../../types/session";

interface Props {
  registers: number[];
  startAddress?: number;
  format?: DisplayFormat;
}

/** 占位寄存器表格 — Phase 2 替换为虚拟滚动 */
export function RegisterGrid({
  registers,
  startAddress = 0,
  format = "Hex",
}: Props) {
  return (
    <div style={{ flex: 1, overflow: "auto" }}>
      <table
        style={{
          width: "100%",
          borderCollapse: "collapse",
          fontFamily: "var(--font-mono, monospace)",
          fontSize: 12,
        }}
      >
        <thead>
          <tr
            style={{
              background: "var(--grid-header)",
              position: "sticky",
              top: 0,
              zIndex: 1,
            }}
          >
            <th style={thStyle}>地址</th>
            <th style={thStyle}>值</th>
            <th style={thStyle}>描述</th>
          </tr>
        </thead>
        <tbody>
          {registers.map((val, i) => (
            <tr
              key={i}
              style={{
                background:
                  i % 2 === 0
                    ? "var(--grid-row-even)"
                    : "var(--grid-row-odd)",
              }}
            >
              <td style={tdStyle}>
                {(startAddress + i).toString().padStart(5, "0")}
              </td>
              <td style={{ ...tdStyle, color: "var(--accent-green)" }}>
                {formatRegisterValue(val, format)}
              </td>
              <td style={{ ...tdStyle, color: "var(--text-muted)" }}>—</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

const thStyle: React.CSSProperties = {
  padding: "6px 12px",
  textAlign: "left",
  fontWeight: 600,
  fontSize: 11,
  color: "var(--text-secondary)",
  borderBottom: "1px solid var(--grid-border)",
  textTransform: "uppercase",
  letterSpacing: "0.05em",
};

const tdStyle: React.CSSProperties = {
  padding: "4px 12px",
  borderBottom: "1px solid var(--grid-border)",
  color: "var(--text-primary)",
};
