/**
 * [INPUT]: 依赖 app/Layout, features/session/NewSessionDialog, hooks/useSessionEvents
 * [OUTPUT]: 对外提供 App 根组件
 * [POS]: app 入口组件，组装布局、全局弹窗、后端事件监听
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { Layout } from "./Layout";
import { NewSessionDialog } from "../features/session/NewSessionDialog";
import { useSessionEvents } from "../hooks/useSessionEvents";

export function App() {
  // 根级挂载：监听后端 status/registers/frames 事件
  useSessionEvents();

  return (
    <>
      <Layout />
      <NewSessionDialog />
    </>
  );
}
