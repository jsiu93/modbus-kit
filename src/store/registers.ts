/**
 * [INPUT]: 依赖 types/register 的 RegisterBank
 * [OUTPUT]: 对外提供 useRegisterStore
 * [POS]: store 层的寄存器数据，按 sessionId 索引的寄存器快照
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { create } from "zustand";
import type { RegisterBank } from "../types/register";

interface RegisterStore {
  data: Map<string, RegisterBank>;

  setRegisters: (sessionId: string, bank: RegisterBank) => void;
  clearRegisters: (sessionId: string) => void;
}

export const useRegisterStore = create<RegisterStore>((set) => ({
  data: new Map(),

  setRegisters: (sessionId, bank) =>
    set((state) => {
      const next = new Map(state.data);
      next.set(sessionId, bank);
      return { data: next };
    }),

  clearRegisters: (sessionId) =>
    set((state) => {
      const next = new Map(state.data);
      next.delete(sessionId);
      return { data: next };
    }),
}));
