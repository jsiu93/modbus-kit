/**
 * [INPUT]: 依赖 app/App, styles/global.css
 * [OUTPUT]: 应用入口，挂载 React 根组件
 * [POS]: 前端入口文件
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./app/App";
import "./styles/global.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
