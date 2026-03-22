/**
 * [INPUT]: 依赖 hooks/useTauriEvent, store/sessions, store/registers, store/logs, types/events
 * [OUTPUT]: 对外提供 useSessionEvents hook
 * [POS]: hooks 层，统一监听后端 BatchEmitter 推送的三类事件
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useTauriEvent } from "./useTauriEvent";
import { useSessionStore } from "../store/sessions";
import { useRegisterStore } from "../store/registers";
import { useLogStore } from "../store/logs";
import type {
  RegisterUpdatePayload,
  FrameBatchPayload,
  StatusChangePayload,
} from "../types/events";

/** 挂载在 App 根组件，监听后端所有会话事件 */
export function useSessionEvents() {
  const updateStatus = useSessionStore((s) => s.updateStatus);
  const setRegisters = useRegisterStore((s) => s.setRegisters);
  const appendBatch = useLogStore((s) => s.appendBatch);

  useTauriEvent<StatusChangePayload>("session:status", (p) => {
    updateStatus(p.session_id, p.status);
  });

  useTauriEvent<RegisterUpdatePayload>("session:registers", (p) => {
    setRegisters(p.session_id, p.bank);
  });

  useTauriEvent<FrameBatchPayload>("session:frames", (p) => {
    appendBatch(p.session_id, p.frames);
  });
}
