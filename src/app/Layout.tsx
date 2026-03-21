/**
 * [INPUT]: 依赖 react-resizable-panels
 * [INPUT]: 依赖 features/session/SessionSidebar
 * [INPUT]: 依赖 features/log/FrameLogPanel
 * [INPUT]: 依赖 features/master/MasterWorkspace
 * [INPUT]: 依赖 features/slave/SlaveWorkspace
 * [INPUT]: 依赖 features/project/WelcomePage
 * [INPUT]: 依赖 hooks/useSession, store/sessions
 * [OUTPUT]: 对外提供 Layout 组件
 * [POS]: app 的三栏布局骨架，整个工作台的空间分配
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import {
  Panel,
  PanelGroup,
  PanelResizeHandle,
} from "react-resizable-panels";

import { SessionSidebar } from "../features/session/SessionSidebar";
import { FrameLogPanel } from "../features/log/FrameLogPanel";
import { MasterWorkspace } from "../features/master/MasterWorkspace";
import { SlaveWorkspace } from "../features/slave/SlaveWorkspace";
import { WelcomePage } from "../features/project/WelcomePage";
import { useActiveSession } from "../hooks/useSession";

export function Layout() {
  const active = useActiveSession();

  return (
    <div style={{ height: "100vh", width: "100vw", display: "flex", flexDirection: "column" }}>
      {/* 顶栏 */}
      <Titlebar />

      {/* 主体三栏 */}
      <div style={{ flex: 1, display: "flex", overflow: "hidden" }}>
        <PanelGroup direction="horizontal">
          {/* 左侧：会话导航 */}
          <Panel defaultSize={18} minSize={14} maxSize={30}>
            <SessionSidebar />
          </Panel>

          <PanelResizeHandle style={resizeHandleV} />

          {/* 右侧：工作区 + 日志 */}
          <Panel defaultSize={82}>
            <PanelGroup direction="vertical">
              {/* 中央工作区 */}
              <Panel defaultSize={70} minSize={30}>
                <div
                  className="panel"
                  style={{ height: "100%", borderRadius: 0 }}
                >
                  {active ? (
                    active.role === "Master" ? (
                      <MasterWorkspace session={active} />
                    ) : (
                      <SlaveWorkspace session={active} />
                    )
                  ) : (
                    <WelcomePage />
                  )}
                </div>
              </Panel>

              <PanelResizeHandle style={resizeHandleH} />

              {/* 底部日志面板 */}
              <Panel defaultSize={30} minSize={15} maxSize={60}>
                <FrameLogPanel />
              </Panel>
            </PanelGroup>
          </Panel>
        </PanelGroup>
      </div>
    </div>
  );
}

/** 顶部标题栏 */
function Titlebar() {
  return (
    <div
      style={{
        height: 36,
        background: "var(--bg-surface)",
        borderBottom: "1px solid var(--panel-border)",
        display: "flex",
        alignItems: "center",
        paddingLeft: 80,
        paddingRight: 12,
        // @ts-expect-error Tauri 窗口拖拽需要此私有属性
        WebkitAppRegion: "drag",
        fontSize: 12,
        color: "var(--text-secondary)",
        fontWeight: 500,
        gap: 12,
        flexShrink: 0,
      }}
    >
      <span style={{ fontWeight: 700, color: "var(--text-primary)" }}>
        Modbus Kit
      </span>
      <span style={{ color: "var(--text-muted)" }}>v0.1.0</span>
    </div>
  );
}

const resizeHandleV: React.CSSProperties = {
  width: 1,
  background: "var(--panel-border)",
  cursor: "col-resize",
};

const resizeHandleH: React.CSSProperties = {
  height: 1,
  background: "var(--panel-border)",
  cursor: "row-resize",
};
