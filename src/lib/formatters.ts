/**
 * [OUTPUT]: 对外提供寄存器值格式化工具函数
 * [POS]: lib 层，纯函数，将 u16 原始值按指定格式转为显示字符串
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import type { ByteOrder, DisplayFormat } from "../types/session";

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

/** 将两个连续 u16 按字节序组合为 4 字节 */
function regsToBytes(r0: number, r1: number, byteOrder: ByteOrder): number[] {
  const r0h = (r0 >> 8) & 0xff, r0l = r0 & 0xff;
  const r1h = (r1 >> 8) & 0xff, r1l = r1 & 0xff;

  switch (byteOrder) {
    case "BigEndian":    return [r0h, r0l, r1h, r1l]; // ABCD
    case "LittleEndian": return [r1h, r1l, r0h, r0l]; // CDAB
    case "WordSwap":     return [r0l, r0h, r1l, r1h]; // BADC
    case "ByteSwap":     return [r1l, r1h, r0l, r0h]; // DCBA
  }
}

/** 4 字节转 Float32 */
function bytesToF32(bytes: number[]): number {
  const buf = new ArrayBuffer(4);
  const view = new DataView(buf);
  bytes.forEach((b, i) => view.setUint8(i, b));
  return view.getFloat32(0, false);
}

/** 4 字节转 Uint32 */
function bytesToU32(bytes: number[]): number {
  return ((bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3]) >>> 0;
}

/** 4 字节转 Int32 */
function bytesToI32(bytes: number[]): number {
  return (bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3];
}

/** 格式化双寄存器值（F32/U32/I32） */
export function formatPairValue(
  r0: number,
  r1: number,
  format: DisplayFormat,
  byteOrder: ByteOrder,
): string {
  const bytes = regsToBytes(r0, r1, byteOrder);

  switch (format) {
    case "F32": {
      const v = bytesToF32(bytes);
      if (Number.isNaN(v)) return "NaN";
      if (!Number.isFinite(v)) return v > 0 ? "+Inf" : "-Inf";
      return v.toFixed(4);
    }
    case "U32":
      return bytesToU32(bytes).toString();
    case "I32":
      return bytesToI32(bytes).toString();
    default:
      return formatRegisterValue(r0, format);
  }
}

/** 判断格式是否需要双寄存器 */
export function isPairFormat(format: DisplayFormat): boolean {
  return format === "F32" || format === "U32" || format === "I32";
}
