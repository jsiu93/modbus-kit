/**
 * [INPUT]: 依赖 features/slave/SlaveToolbar, features/slave/SlaveRegisterEditor, features/slave/ExceptionRulePanel
 * [OUTPUT]: 对外提供 SlaveWorkspace 组件
 * [POS]: features/slave 的主工作区，组装 Slave 会话的完整界面
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { SlaveToolbar } from "./SlaveToolbar";
import { SlaveRegisterEditor } from "./SlaveRegisterEditor";
import { ExceptionRulePanel } from "./ExceptionRulePanel";
import type { SessionMeta } from "../../types/session";

interface Props {
  session: SessionMeta;
}

export function SlaveWorkspace({ session }: Props) {
  const isListening = session.status === "Listening";

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <SlaveToolbar session={session} />

      <div style={{ flex: 1, display: "flex", overflow: "hidden" }}>
        {/* 寄存器编辑器 */}
        <div style={{ flex: 3, overflow: "hidden" }}>
          <SlaveRegisterEditor session={session} />
        </div>

        {/* 异常规则面板 */}
        <div style={{ width: 260, flexShrink: 0, overflow: "hidden" }}>
          <ExceptionRulePanel sessionId={session.id} isListening={isListening} />
        </div>
      </div>
    </div>
  );
}
