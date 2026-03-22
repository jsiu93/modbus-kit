/**
 * [INPUT]: 依赖 types/session 的 SessionMeta, SessionId
 * [OUTPUT]: 对外提供 useSessionStore
 * [POS]: store 层的会话管理，前端对会话列表和活动会话的真相源
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { create } from "zustand";
import type { SessionId, SessionMeta } from "../types/session";

interface SessionStore {
  sessions: Map<SessionId, SessionMeta>;
  activeSessionId: SessionId | null;

  setSessions: (list: SessionMeta[]) => void;
  addSession: (meta: SessionMeta) => void;
  removeSession: (id: SessionId) => void;
  setActive: (id: SessionId | null) => void;
  updateStatus: (id: SessionId, status: SessionMeta["status"]) => void;
  updateMeta: (meta: SessionMeta) => void;
}

export const useSessionStore = create<SessionStore>((set) => ({
  sessions: new Map(),
  activeSessionId: null,

  setSessions: (list) =>
    set({ sessions: new Map(list.map((s) => [s.id, s])) }),

  addSession: (meta) =>
    set((state) => {
      const next = new Map(state.sessions);
      next.set(meta.id, meta);
      return { sessions: next, activeSessionId: meta.id };
    }),

  removeSession: (id) =>
    set((state) => {
      const next = new Map(state.sessions);
      next.delete(id);
      const activeSessionId =
        state.activeSessionId === id ? null : state.activeSessionId;
      return { sessions: next, activeSessionId };
    }),

  setActive: (id) => set({ activeSessionId: id }),

  updateStatus: (id, status) =>
    set((state) => {
      const session = state.sessions.get(id);
      if (!session) return state;
      const next = new Map(state.sessions);
      next.set(id, { ...session, status });
      return { sessions: next };
    }),

  updateMeta: (meta) =>
    set((state) => {
      const next = new Map(state.sessions);
      next.set(meta.id, meta);
      return { sessions: next };
    }),
}));
