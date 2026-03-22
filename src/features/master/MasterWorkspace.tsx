/**
 * [INPUT]: 依赖 hooks/useSession, store/registers, features/master/MasterToolbar, features/register/*
 * [OUTPUT]: 对外提供 MasterWorkspace 组件
 * [POS]: features/master 的主工作区，Master 会话的中央内容区
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useState } from "react";
import { RegisterGrid } from "../register/RegisterGrid";
import { FormatSwitcher } from "../register/FormatSwitcher";
import { WriteDialog } from "../register/WriteDialog";
import { MasterToolbar } from "./MasterToolbar";
import { useRegisterStore } from "../../store/registers";
import type { SessionMeta } from "../../types/session";

interface Props {
  session: SessionMeta;
}

export function MasterWorkspace({ session }: Props) {
  const [showWrite, setShowWrite] = useState(false);
  const bank = useRegisterStore((s) => s.data.get(session.id));

  // 根据数据区选择寄存器数组和起始地址
  const registers = bank?.holding_registers ?? [];
  const startAddress = 40001;

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%", gap: 1 }}>
      <MasterToolbar session={session} onWrite={() => setShowWrite(true)} />

      <div style={{
        padding: "4px 12px",
        background: "var(--panel-header)",
        borderBottom: "1px solid var(--panel-border)",
        display: "flex",
        alignItems: "center",
        gap: 8,
        flexShrink: 0,
      }}>
        <FormatSwitcher session={session} />
        <span style={{ fontSize: 10, color: "var(--text-muted)" }}>
          {registers.length} 寄存器
        </span>
      </div>

      <RegisterGrid
        registers={registers}
        startAddress={startAddress}
        format={session.display_format}
        byteOrder={session.byte_order}
        onCellClick={() => setShowWrite(true)}
      />

      {showWrite && (
        <WriteDialog
          sessionId={session.id}
          onClose={() => setShowWrite(false)}
        />
      )}
    </div>
  );
}
