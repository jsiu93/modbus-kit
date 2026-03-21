/**
 * [INPUT]: 依赖 store/sessions
 * [OUTPUT]: 对外提供 useActiveSession hook
 * [POS]: hooks 层，获取当前活动会话的快捷方式
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useSessionStore } from "../store/sessions";
import type { SessionMeta } from "../types/session";

export function useActiveSession(): SessionMeta | null {
  const activeId = useSessionStore((s) => s.activeSessionId);
  const sessions = useSessionStore((s) => s.sessions);
  if (!activeId) return null;
  return sessions.get(activeId) ?? null;
}
