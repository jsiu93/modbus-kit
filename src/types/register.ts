/**
 * [OUTPUT]: 寄存器相关 TypeScript 类型
 * [POS]: types 模块，寄存器数据和展示格式类型
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

export type DataArea =
  | "Coils"
  | "DiscreteInputs"
  | "HoldingRegisters"
  | "InputRegisters";

export interface RegisterBank {
  coils: boolean[];
  discrete_inputs: boolean[];
  holding_registers: number[];
  input_registers: number[];
}
