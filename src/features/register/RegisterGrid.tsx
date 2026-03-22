/**
 * [INPUT]: 依赖 lib/formatters, types/session
 * [OUTPUT]: 对外提供 RegisterGrid 组件
 * [POS]: features/register 的核心表格，手写虚拟滚动，Master/Slave 共用
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useCallback, useRef, useState } from "react";
import { formatRegisterValue, formatPairValue, isPairFormat } from "../../lib/formatters";
import type { ByteOrder, DisplayFormat } from "../../types/session";

const ROW_HEIGHT = 28;
const OVERSCAN = 5;

interface Props {
  registers: number[];
  startAddress?: number;
  format?: DisplayFormat;
  byteOrder?: ByteOrder;
  onCellClick?: (address: number) => void;
}

export function RegisterGrid({
  registers,
  startAddress = 0,
  format = "Hex",
  byteOrder = "BigEndian",
  onCellClick,
}: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [containerHeight, setContainerHeight] = useState(600);

  const handleScroll = useCallback((e: React.UIEvent<HTMLDivElement>) => {
    setScrollTop(e.currentTarget.scrollTop);
    setContainerHeight(e.currentTarget.clientHeight);
  }, []);

  const pair = isPairFormat(format);
  const totalRows = registers.length;
  const startIdx = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN);
  const endIdx = Math.min(totalRows, Math.ceil((scrollTop + containerHeight) / ROW_HEIGHT) + OVERSCAN);

  const renderValue = (index: number): string => {
    if (pair && index + 1 < registers.length) {
      return formatPairValue(registers[index], registers[index + 1], format, byteOrder);
    }
    return formatRegisterValue(registers[index], format);
  };

  return (
    <div
      ref={containerRef}
      onScroll={handleScroll}
      style={{ flex: 1, overflow: "auto" }}
    >
      {/* 表头 */}
      <div style={{
        position: "sticky",
        top: 0,
        zIndex: 1,
        background: "var(--grid-header)",
        display: "flex",
        borderBottom: "1px solid var(--grid-border)",
        fontSize: 11,
        fontWeight: 600,
        color: "var(--text-secondary)",
        textTransform: "uppercase" as const,
        letterSpacing: "0.05em",
      }}>
        <div style={{ width: 80, padding: "6px 12px" }}>地址</div>
        <div style={{ width: 140, padding: "6px 12px" }}>值</div>
        <div style={{ flex: 1, padding: "6px 12px" }}>描述</div>
      </div>

      {/* 虚拟滚动容器 */}
      <div style={{ height: totalRows * ROW_HEIGHT, position: "relative" }}>
        <div style={{
          position: "absolute",
          top: startIdx * ROW_HEIGHT,
          left: 0,
          right: 0,
        }}>
          {Array.from({ length: endIdx - startIdx }, (_, i) => {
            const idx = startIdx + i;
            const addr = startAddress + idx;
            return (
              <div
                key={idx}
                onClick={() => onCellClick?.(addr)}
                style={{
                  display: "flex",
                  height: ROW_HEIGHT,
                  alignItems: "center",
                  background: idx % 2 === 0 ? "var(--grid-row-even)" : "var(--grid-row-odd)",
                  borderBottom: "1px solid var(--grid-border)",
                  cursor: onCellClick ? "pointer" : "default",
                  fontFamily: "var(--font-mono, monospace)",
                  fontSize: 12,
                }}
              >
                <div style={{ width: 80, padding: "0 12px", color: "var(--text-primary)" }}>
                  {addr.toString().padStart(5, "0")}
                </div>
                <div style={{ width: 140, padding: "0 12px", color: "var(--accent-green)" }}>
                  {renderValue(idx)}
                </div>
                <div style={{ flex: 1, padding: "0 12px", color: "var(--text-muted)" }}>—</div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
