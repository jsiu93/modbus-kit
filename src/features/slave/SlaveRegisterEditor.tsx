/**
 * [INPUT]: 依赖 store/registers, features/register/RegisterGrid, features/register/FormatSwitcher, lib/tauri-api
 * [OUTPUT]: 对外提供 SlaveRegisterEditor 组件
 * [POS]: features/slave 的寄存器编辑器，四区 Tab 切换 + 可编辑网格
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useMemo, useState, useRef, useEffect } from "react";
import { RegisterGrid } from "../register/RegisterGrid";
import { FormatSwitcher } from "../register/FormatSwitcher";
import { useRegisterStore } from "../../store/registers";
import { api } from "../../lib/tauri-api";
import type { SessionMeta } from "../../types/session";
import type { DataArea } from "../../types/register";

interface Props {
  session: SessionMeta;
}

interface AreaTab {
  id: string;
  label: string;
  area: DataArea;
  startAddr: number;
  isCoil: boolean;
}

const AREA_TABS: AreaTab[] = [
  { id: "holding", label: "Holding", area: "HoldingRegisters", startAddr: 40001, isCoil: false },
  { id: "input", label: "Input", area: "InputRegisters", startAddr: 30001, isCoil: false },
  { id: "coils", label: "Coils", area: "Coils", startAddr: 1, isCoil: true },
  { id: "discrete", label: "Discrete", area: "DiscreteInputs", startAddr: 10001, isCoil: true },
];

export function SlaveRegisterEditor({ session }: Props) {
  const [activeTabId, setActiveTabId] = useState("holding");
  const [editIndex, setEditIndex] = useState<number | null>(null);
  const [editValue, setEditValue] = useState("");
  const editRef = useRef<HTMLInputElement>(null);

  const bank = useRegisterStore((s) => s.data.get(session.id));
  const tab = AREA_TABS.find((t) => t.id === activeTabId)!;

  // 切换 Tab 时清除编辑状态
  useEffect(() => {
    setEditIndex(null);
  }, [activeTabId]);

  // 聚焦编辑输入框
  useEffect(() => {
    if (editIndex !== null) editRef.current?.focus();
  }, [editIndex]);

  // 当前 Tab 的数据
  const data = useMemo(() => {
    if (!bank) return [] as number[];
    switch (tab.area) {
      case "Coils": return bank.coils.map((b) => (b ? 1 : 0));
      case "DiscreteInputs": return bank.discrete_inputs.map((b) => (b ? 1 : 0));
      case "HoldingRegisters": return bank.holding_registers;
      case "InputRegisters": return bank.input_registers;
    }
  }, [bank, tab.area]);

  const handleCellClick = (displayAddr: number) => {
    const index = displayAddr - tab.startAddr;
    if (tab.isCoil) {
      // 线圈：点击直接切换
      const current = tab.area === "Coils"
        ? bank?.coils[index] ?? false
        : bank?.discrete_inputs[index] ?? false;
      api.setSlaveCoil(session.id, tab.area, index, !current)
        .catch((e) => console.error("切换线圈失败:", e));
    } else {
      // 寄存器：打开编辑栏
      setEditIndex(index);
      setEditValue((data[index] ?? 0).toString());
    }
  };

  const commitEdit = async () => {
    if (editIndex === null) return;
    const val = parseInt(editValue, 10);
    if (isNaN(val) || val < 0 || val > 65535) return;
    try {
      await api.setSlaveRegister(session.id, tab.area, editIndex, val);
    } catch (e) {
      console.error("写入寄存器失败:", e);
    }
    setEditIndex(null);
  };

  const handleEditKey = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") commitEdit();
    if (e.key === "Escape") setEditIndex(null);
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      {/* Tab 栏 */}
      <div style={{
        display: "flex",
        gap: 0,
        background: "var(--panel-header)",
        borderBottom: "1px solid var(--panel-border)",
        flexShrink: 0,
      }}>
        {AREA_TABS.map((t) => (
          <button
            key={t.id}
            onClick={() => setActiveTabId(t.id)}
            style={{
              padding: "6px 16px",
              fontSize: 11,
              fontWeight: t.id === activeTabId ? 600 : 400,
              background: t.id === activeTabId ? "var(--bg-surface)" : "transparent",
              color: t.id === activeTabId ? "var(--text-primary)" : "var(--text-muted)",
              border: "none",
              borderBottom: t.id === activeTabId ? "2px solid var(--accent-blue)" : "2px solid transparent",
              cursor: "pointer",
            }}
          >
            {t.label}
          </button>
        ))}

        <div style={{ flex: 1 }} />

        {/* 寄存器 Tab 显示格式切换 */}
        {!tab.isCoil && (
          <div style={{ display: "flex", alignItems: "center", paddingRight: 8 }}>
            <FormatSwitcher session={session} />
          </div>
        )}

        <span style={{
          fontSize: 10,
          color: "var(--text-muted)",
          alignSelf: "center",
          paddingRight: 12,
        }}>
          {data.length} {tab.isCoil ? "线圈" : "寄存器"}
        </span>
      </div>

      {/* 编辑栏（仅寄存器 Tab 且选中时显示） */}
      {editIndex !== null && !tab.isCoil && (
        <div style={{
          padding: "4px 12px",
          background: "var(--bg-elevated)",
          borderBottom: "1px solid var(--panel-border)",
          display: "flex",
          alignItems: "center",
          gap: 8,
          fontSize: 11,
          flexShrink: 0,
        }}>
          <span style={{ color: "var(--text-muted)" }}>
            {tab.label} @{(editIndex + tab.startAddr).toString().padStart(5, "0")}
          </span>
          <input
            ref={editRef}
            type="number"
            min={0}
            max={65535}
            value={editValue}
            onChange={(e) => setEditValue(e.target.value)}
            onKeyDown={handleEditKey}
            onBlur={commitEdit}
            style={{
              width: 100,
              padding: "2px 6px",
              background: "var(--bg-base)",
              border: "1px solid var(--accent-blue)",
              borderRadius: 3,
              color: "var(--text-primary)",
              fontSize: 12,
              fontFamily: "var(--font-mono, monospace)",
              outline: "none",
            }}
          />
          <span style={{ color: "var(--text-muted)", fontSize: 10 }}>
            Enter 确认 · Esc 取消
          </span>
        </div>
      )}

      {/* 网格 */}
      <RegisterGrid
        registers={data}
        startAddress={tab.startAddr}
        format={tab.isCoil ? "U16" : session.display_format}
        byteOrder={session.byte_order}
        onCellClick={handleCellClick}
      />
    </div>
  );
}
