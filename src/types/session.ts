/**
 * [OUTPUT]: 会话相关的所有 TypeScript 类型
 * [POS]: types 模块，前后端共享的会话类型定义
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

export type SessionId = string;

export type TransportType = "Tcp" | "Rtu";

export type SessionRole = "Master" | "Slave";

export type SessionStatus =
  | "Idle"
  | "Connecting"
  | "Connected"
  | "Polling"
  | "Listening"
  | "Disconnected"
  | "Error";

/// Slave 异常行为模拟
export type ExceptionBehavior =
  | "Normal"
  | "IllegalFunction"
  | "IllegalDataAddress"
  | "IllegalDataValue"
  | { Timeout: { ms: number } };

export interface ExceptionRule {
  area: import("./register").DataArea;
  address: number;
  behavior: ExceptionBehavior;
}

export type DisplayFormat =
  | "U16" | "I16" | "U32" | "I32"
  | "F32" | "F64" | "Hex" | "Binary" | "Ascii";

export type ByteOrder =
  | "BigEndian" | "LittleEndian" | "WordSwap" | "ByteSwap";

export interface TcpConfig {
  host: string;
  port: number;
  unit_id: number;
  timeout_ms: number;
}

export interface RtuConfig {
  port_name: string;
  baud_rate: number;
  data_bits: number;
  stop_bits: number;
  parity: string;
  unit_id: number;
  timeout_ms: number;
}

export type SessionConfig =
  | { transport: "Tcp" } & TcpConfig
  | { transport: "Rtu" } & RtuConfig;

export interface SessionMeta {
  id: SessionId;
  name: string;
  role: SessionRole;
  transport: TransportType;
  status: SessionStatus;
  display_format: DisplayFormat;
  byte_order: ByteOrder;
}

export interface CreateSessionRequest {
  name: string;
  role: SessionRole;
  config: SessionConfig;
}

export interface SerialPortInfo {
  name: string;
  description: string;
}

export interface PollDefinition {
  function_code: number;
  start_address: number;
  quantity: number;
  interval_ms: number;
  enabled: boolean;
}
