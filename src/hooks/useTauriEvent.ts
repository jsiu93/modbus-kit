/**
 * [INPUT]: 依赖 @tauri-apps/api/event
 * [OUTPUT]: 对外提供 useTauriEvent hook
 * [POS]: hooks 层，Tauri 事件监听的 RAF 节流封装
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { useEffect, useRef } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/**
 * 监听 Tauri 后端事件，自动 RAF 节流
 * 确保 store 更新不超过 ~60次/秒
 */
export function useTauriEvent<T>(
  event: string,
  handler: (payload: T) => void,
) {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let rafId = 0;
    let pending: T | null = null;
    let unlisten: UnlistenFn | null = null;

    listen<T>(event, ({ payload }) => {
      pending = payload;
      if (!rafId) {
        rafId = requestAnimationFrame(() => {
          if (pending !== null) handlerRef.current(pending);
          pending = null;
          rafId = 0;
        });
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      if (rafId) cancelAnimationFrame(rafId);
      unlisten?.();
    };
  }, [event]);
}
