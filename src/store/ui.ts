/**
 * [OUTPUT]: 对外提供 useUIStore
 * [POS]: store 层的 UI 状态，主题、面板、弹窗等瞬态 UI 状态
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { create } from "zustand";

export type Theme = "dark" | "light";

interface UIStore {
  theme: Theme;
  showNewSessionDialog: boolean;
  bottomPanelHeight: number;

  setTheme: (theme: Theme) => void;
  toggleNewSessionDialog: () => void;
  setBottomPanelHeight: (h: number) => void;
}

export const useUIStore = create<UIStore>((set) => ({
  theme: "dark",
  showNewSessionDialog: false,
  bottomPanelHeight: 200,

  setTheme: (theme) => set({ theme }),
  toggleNewSessionDialog: () =>
    set((s) => ({ showNewSessionDialog: !s.showNewSessionDialog })),
  setBottomPanelHeight: (h) => set({ bottomPanelHeight: h }),
}));
