/**
 * [OUTPUT]: 对外提供 useProjectStore
 * [POS]: store 层的工程管理，保存/加载状态和脏标记
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { create } from "zustand";

interface ProjectStore {
  name: string;
  filePath: string | null;
  dirty: boolean;

  setProject: (name: string, filePath: string | null) => void;
  markDirty: () => void;
  markClean: () => void;
}

export const useProjectStore = create<ProjectStore>((set) => ({
  name: "未命名项目",
  filePath: null,
  dirty: false,

  setProject: (name, filePath) => set({ name, filePath, dirty: false }),
  markDirty: () => set({ dirty: true }),
  markClean: () => set({ dirty: false }),
}));
