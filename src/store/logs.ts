/**
 * [INPUT]: 依赖 types/log 的 RawFrame
 * [OUTPUT]: 对外提供 useLogStore
 * [POS]: store 层的日志管理，按 sessionId 索引，自动淘汰旧条目
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { create } from "zustand";
import type { RawFrame } from "../types/log";

const MAX_ENTRIES = 5000;

interface LogStore {
  entries: Map<string, RawFrame[]>;
  paused: Set<string>;

  appendBatch: (sessionId: string, frames: RawFrame[]) => void;
  clear: (sessionId: string) => void;
  togglePause: (sessionId: string) => void;
  isPaused: (sessionId: string) => boolean;
}

export const useLogStore = create<LogStore>((set, get) => ({
  entries: new Map(),
  paused: new Set(),

  appendBatch: (sessionId, frames) =>
    set((state) => {
      if (state.paused.has(sessionId)) return state;
      const next = new Map(state.entries);
      const existing = next.get(sessionId) ?? [];
      const merged = [...existing, ...frames];
      // 淘汰超出上限的旧条目
      next.set(
        sessionId,
        merged.length > MAX_ENTRIES
          ? merged.slice(merged.length - MAX_ENTRIES)
          : merged,
      );
      return { entries: next };
    }),

  clear: (sessionId) =>
    set((state) => {
      const next = new Map(state.entries);
      next.set(sessionId, []);
      return { entries: next };
    }),

  togglePause: (sessionId) =>
    set((state) => {
      const next = new Set(state.paused);
      next.has(sessionId) ? next.delete(sessionId) : next.add(sessionId);
      return { paused: next };
    }),

  isPaused: (sessionId) => get().paused.has(sessionId),
}));
