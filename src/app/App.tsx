/**
 * [INPUT]: 依赖 app/Layout, features/session/NewSessionDialog
 * [OUTPUT]: 对外提供 App 根组件
 * [POS]: app 入口组件，组装布局和全局弹窗
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { Layout } from "./Layout";
import { NewSessionDialog } from "../features/session/NewSessionDialog";

export function App() {
  return (
    <>
      <Layout />
      <NewSessionDialog />
    </>
  );
}
