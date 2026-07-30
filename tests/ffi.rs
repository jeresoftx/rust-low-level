use rust_low_level::ffi::MessageHeader;

#[test]
fn header_preserves_explicit_protocol_fields() {
    let header = MessageHeader::new(7, 512, 42);

    assert_eq!(header.kind, 7);
    assert_eq!(header.payload_len, 512);
    assert_eq!(header.request_id, 42);
}

#[test]
fn header_has_c_compatible_field_order_contract() {
    assert_eq!(std::mem::size_of::<MessageHeader>(), 8);
    assert_eq!(std::mem::align_of::<MessageHeader>(), 4);
}
