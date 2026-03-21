/**
 * [OUTPUT]: 日志相关 TypeScript 类型
 * [POS]: types 模块，原始帧日志和事件日志类型
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

export type FrameDirection = "Tx" | "Rx";

export interface RawFrame {
  seq: number;
  session_id: string;
  direction: FrameDirection;
  timestamp: string;
  hex_data: string;
  summary: string | null;
  is_error: boolean;
  error_msg: string | null;
}
