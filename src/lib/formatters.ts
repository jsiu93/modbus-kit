/**
 * [OUTPUT]: 对外提供寄存器值格式化工具函数
 * [POS]: lib 层，纯函数，将 u16 原始值按指定格式转为显示字符串
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import type { DisplayFormat } from "../types/session";

/** 将单个 u16 值按指定格式转为字符串 */
export function formatRegisterValue(
  value: number,
  format: DisplayFormat,
): string {
  switch (format) {
    case "Hex":
      return "0x" + value.toString(16).toUpperCase().padStart(4, "0");
    case "U16":
      return value.toString();
    case "I16": {
      const signed = value > 0x7fff ? value - 0x10000 : value;
      return signed.toString();
    }
    case "Binary":
      return value.toString(2).padStart(16, "0");
    case "Ascii": {
      const hi = (value >> 8) & 0xff;
      const lo = value & 0xff;
      const ch = (c: number) => (c >= 32 && c <= 126 ? String.fromCharCode(c) : ".");
      return ch(hi) + ch(lo);
    }
    default:
      return value.toString();
  }
}
