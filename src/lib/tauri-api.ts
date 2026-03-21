/**
 * [INPUT]: 依赖 @tauri-apps/api/core 的 invoke
 * [OUTPUT]: 对外提供所有 Tauri command 的类型安全封装
 * [POS]: lib 层，前端调用后端的唯一通道
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { invoke } from "@tauri-apps/api/core";
import type {
  CreateSessionRequest,
  SessionMeta,
  SerialPortInfo,
} from "../types/session";
import type { RegisterBank } from "../types/register";

export const api = {
  createSession: (request: CreateSessionRequest) =>
    invoke<SessionMeta>("create_session", { request }),

  listSessions: () =>
    invoke<SessionMeta[]>("list_sessions"),

  getSession: (sessionId: string) =>
    invoke<SessionMeta>("get_session", { sessionId }),

  removeSession: (sessionId: string) =>
    invoke<boolean>("remove_session", { sessionId }),

  getRegisters: (sessionId: string) =>
    invoke<RegisterBank>("get_registers", { sessionId }),

  listSerialPorts: () =>
    invoke<SerialPortInfo[]>("list_serial_ports"),
};
