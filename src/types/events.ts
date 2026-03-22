/**
 * [OUTPUT]: 后端事件载荷类型
 * [POS]: types 模块，BatchEmitter 推送的前端事件载荷定义
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import type { RegisterBank } from "./register";
import type { RawFrame } from "./log";
import type { SessionStatus } from "./session";

export interface RegisterUpdatePayload {
  session_id: string;
  bank: RegisterBank;
}

export interface FrameBatchPayload {
  session_id: string;
  frames: RawFrame[];
}

export interface StatusChangePayload {
  session_id: string;
  status: SessionStatus;
  error_msg: string | null;
}
