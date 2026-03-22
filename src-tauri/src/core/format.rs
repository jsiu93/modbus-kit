/**
 * [INPUT]: 依赖 core/register 的 DisplayFormat, ByteOrder
 * [OUTPUT]: 对外提供 format_value, regs_to_f32, regs_to_i32, regs_to_u32
 * [POS]: core 模块的寄存器值格式化，处理多寄存器组合 + 字节序转换
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

use crate::core::register::{ByteOrder, DisplayFormat};

/// 将两个连续寄存器按字节序组合为 4 字节
fn regs_to_bytes(regs: &[u16; 2], byte_order: ByteOrder) -> [u8; 4] {
    let (r0h, r0l) = ((regs[0] >> 8) as u8, (regs[0] & 0xFF) as u8);
    let (r1h, r1l) = ((regs[1] >> 8) as u8, (regs[1] & 0xFF) as u8);

    match byte_order {
        ByteOrder::BigEndian => [r0h, r0l, r1h, r1l],       // ABCD
        ByteOrder::LittleEndian => [r1h, r1l, r0h, r0l],    // CDAB
        ByteOrder::WordSwap => [r0l, r0h, r1l, r1h],        // BADC
        ByteOrder::ByteSwap => [r1l, r1h, r0l, r0h],        // DCBA
    }
}

pub fn regs_to_u32(regs: &[u16; 2], byte_order: ByteOrder) -> u32 {
    u32::from_be_bytes(regs_to_bytes(regs, byte_order))
}

pub fn regs_to_i32(regs: &[u16; 2], byte_order: ByteOrder) -> i32 {
    i32::from_be_bytes(regs_to_bytes(regs, byte_order))
}

pub fn regs_to_f32(regs: &[u16; 2], byte_order: ByteOrder) -> f32 {
    f32::from_be_bytes(regs_to_bytes(regs, byte_order))
}

/// 格式化单个寄存器值（U16/I16/Hex/Binary/Ascii）
pub fn format_single(value: u16, format: DisplayFormat) -> String {
    match format {
        DisplayFormat::U16 => value.to_string(),
        DisplayFormat::I16 => (value as i16).to_string(),
        DisplayFormat::Hex => format!("0x{:04X}", value),
        DisplayFormat::Binary => format!("{:016b}", value),
        DisplayFormat::Ascii => {
            let hi = (value >> 8) as u8;
            let lo = (value & 0xFF) as u8;
            let ch = |b: u8| if b.is_ascii_graphic() || b == b' ' { b as char } else { '.' };
            format!("{}{}", ch(hi), ch(lo))
        }
        // 多寄存器格式，单值时回退到 U16
        _ => value.to_string(),
    }
}

/// 格式化多寄存器值（F32/I32/U32 需要两个连续寄存器）
pub fn format_pair(regs: &[u16; 2], format: DisplayFormat, byte_order: ByteOrder) -> String {
    match format {
        DisplayFormat::U32 => regs_to_u32(regs, byte_order).to_string(),
        DisplayFormat::I32 => regs_to_i32(regs, byte_order).to_string(),
        DisplayFormat::F32 => {
            let v = regs_to_f32(regs, byte_order);
            if v.is_nan() {
                "NaN".to_string()
            } else if v.is_infinite() {
                if v > 0.0 { "+Inf".to_string() } else { "-Inf".to_string() }
            } else {
                format!("{:.4}", v)
            }
        }
        DisplayFormat::F64 => "F64:需4寄存器".to_string(),
        // 单寄存器格式直接取第一个
        _ => format_single(regs[0], format),
    }
}

/// 判断格式是否需要两个寄存器
pub fn is_pair_format(format: DisplayFormat) -> bool {
    matches!(format, DisplayFormat::U32 | DisplayFormat::I32 | DisplayFormat::F32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u16_format() {
        assert_eq!(format_single(1234, DisplayFormat::U16), "1234");
        assert_eq!(format_single(0xFFFF, DisplayFormat::U16), "65535");
    }

    #[test]
    fn test_i16_format() {
        assert_eq!(format_single(0x7FFF, DisplayFormat::I16), "32767");
        assert_eq!(format_single(0xFFFF, DisplayFormat::I16), "-1");
        assert_eq!(format_single(0x8000, DisplayFormat::I16), "-32768");
    }

    #[test]
    fn test_hex_format() {
        assert_eq!(format_single(0x00AB, DisplayFormat::Hex), "0x00AB");
        assert_eq!(format_single(0, DisplayFormat::Hex), "0x0000");
    }

    #[test]
    fn test_binary_format() {
        assert_eq!(format_single(5, DisplayFormat::Binary), "0000000000000101");
    }

    #[test]
    fn test_ascii_format() {
        // 'H' = 0x48, 'i' = 0x69
        assert_eq!(format_single(0x4869, DisplayFormat::Ascii), "Hi");
        // 不可打印字符替换为 '.'
        assert_eq!(format_single(0x0001, DisplayFormat::Ascii), "..");
    }

    #[test]
    fn test_f32_big_endian() {
        // 1.0f32 = 0x3F800000 → regs = [0x3F80, 0x0000]
        let regs = [0x3F80, 0x0000];
        let v = regs_to_f32(&regs, ByteOrder::BigEndian);
        assert!((v - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_f32_little_endian() {
        // 1.0f32 = 0x3F800000 → LittleEndian: regs = [0x0000, 0x3F80]
        let regs = [0x0000, 0x3F80];
        let v = regs_to_f32(&regs, ByteOrder::LittleEndian);
        assert!((v - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_f32_word_swap() {
        // 1.0f32 = 0x3F800000 → bytes ABCD = [3F, 80, 00, 00]
        // WordSwap (BADC): regs = [0x803F, 0x0000]
        let regs = [0x803F, 0x0000];
        let v = regs_to_f32(&regs, ByteOrder::WordSwap);
        assert!((v - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_f32_byte_swap() {
        // 1.0f32 = 0x3F800000 → bytes ABCD = [3F, 80, 00, 00]
        // ByteSwap (DCBA): regs = [0x0000, 0x803F]
        let regs = [0x0000, 0x803F];
        let v = regs_to_f32(&regs, ByteOrder::ByteSwap);
        assert!((v - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_u32_big_endian() {
        // 0x12345678 → regs = [0x1234, 0x5678]
        let regs = [0x1234, 0x5678];
        assert_eq!(regs_to_u32(&regs, ByteOrder::BigEndian), 0x12345678);
    }

    #[test]
    fn test_i32_negative() {
        // -1i32 = 0xFFFFFFFF → regs = [0xFFFF, 0xFFFF]
        let regs = [0xFFFF, 0xFFFF];
        assert_eq!(regs_to_i32(&regs, ByteOrder::BigEndian), -1);
    }

    #[test]
    fn test_format_pair_f32() {
        let regs = [0x3F80, 0x0000]; // 1.0
        assert_eq!(format_pair(&regs, DisplayFormat::F32, ByteOrder::BigEndian), "1.0000");
    }

    #[test]
    fn test_format_pair_nan() {
        let regs = [0x7FC0, 0x0000]; // NaN
        assert_eq!(format_pair(&regs, DisplayFormat::F32, ByteOrder::BigEndian), "NaN");
    }
}
