//! Operaciones de bits seguras y explícitas.

pub fn set_flag(value: u8, mask: u8) -> u8 {
    value | mask
}
pub fn clear_flag(value: u8, mask: u8) -> u8 {
    value & !mask
}
pub fn has_flag(value: u8, mask: u8) -> bool {
    value & mask == mask
}
pub fn to_big_endian(value: u16) -> [u8; 2] {
    value.to_be_bytes()
}
