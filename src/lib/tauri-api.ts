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
  SessionConfig,
  SerialPortInfo,
  PollDefinition,
  DisplayFormat,
  ByteOrder,
  ExceptionBehavior,
  ExceptionRule,
} from "../types/session";
import type { RegisterBank, DataArea } from "../types/register";

export const api = {
  // 会话 CRUD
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

  // 连接管理
  connectSession: (sessionId: string) =>
    invoke<SessionMeta>("connect_session", { sessionId }),

  disconnectSession: (sessionId: string) =>
    invoke<void>("disconnect_session", { sessionId }),

  // 轮询控制
  startPolling: (sessionId: string, definitions: PollDefinition[]) =>
    invoke<void>("start_polling", { sessionId, definitions }),

  stopPolling: (sessionId: string) =>
    invoke<void>("stop_polling", { sessionId }),

  // 写操作
  writeSingleCoil: (sessionId: string, address: number, value: boolean) =>
    invoke<void>("write_single_coil", { sessionId, address, value }),

  writeSingleRegister: (sessionId: string, address: number, value: number) =>
    invoke<void>("write_single_register", { sessionId, address, value }),

  writeMultipleCoils: (sessionId: string, address: number, values: boolean[]) =>
    invoke<void>("write_multiple_coils", { sessionId, address, values }),

  writeMultipleRegisters: (sessionId: string, address: number, values: number[]) =>
    invoke<void>("write_multiple_registers", { sessionId, address, values }),

  // 配置
  updateSessionConfig: (sessionId: string, config: SessionConfig) =>
    invoke<SessionMeta>("update_session_config", { sessionId, config }),

  updateDisplayFormat: (sessionId: string, format: DisplayFormat, byteOrder: ByteOrder) =>
    invoke<SessionMeta>("update_display_format", { sessionId, format, byteOrder }),

  // Slave 监听管理
  startSlave: (sessionId: string) =>
    invoke<SessionMeta>("start_slave", { sessionId }),

  stopSlave: (sessionId: string) =>
    invoke<void>("stop_slave", { sessionId }),

  // Slave 寄存器操作
  setSlaveRegister: (sessionId: string, area: DataArea, address: number, value: number) =>
    invoke<void>("set_slave_register", { sessionId, area, address, value }),

  setSlaveRegisters: (sessionId: string, area: DataArea, address: number, values: number[]) =>
    invoke<void>("set_slave_registers", { sessionId, area, address, values }),

  setSlaveCoil: (sessionId: string, area: DataArea, address: number, value: boolean) =>
    invoke<void>("set_slave_coil", { sessionId, area, address, value }),

  // 异常规则
  setExceptionRule: (sessionId: string, area: DataArea, address: number, behavior: ExceptionBehavior) =>
    invoke<void>("set_exception_rule", { sessionId, area, address, behavior }),

  clearExceptionRules: (sessionId: string) =>
    invoke<void>("clear_exception_rules", { sessionId }),

  getExceptionRules: (sessionId: string) =>
    invoke<ExceptionRule[]>("get_exception_rules", { sessionId }),
};
