use rust_low_level::bits::{clear_flag, has_flag, set_flag, to_big_endian};

#[test]
fn masks_only_affect_selected_bits() {
    let value = set_flag(0b0001, 0b0100);
    assert!(has_flag(value, 0b0100));
    assert_eq!(clear_flag(value, 0b0100), 0b0001);
}
#[test]
fn bytes_declare_endianness() {
    assert_eq!(to_big_endian(0x1234), [0x12, 0x34]);
}
