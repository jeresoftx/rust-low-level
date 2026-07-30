use rust_low_level::references::head_and_tail;

#[test]
fn borrowed_slice_preserves_element_and_remaining_bounds() {
    let values = [10, 20, 30];
    let (head, tail) = head_and_tail(&values).expect("the slice is not empty");

    assert_eq!(*head, 10);
    assert_eq!(tail, &[20, 30]);
}

#[test]
fn empty_slice_has_no_head_or_tail() {
    assert_eq!(head_and_tail::<u8>(&[]), None);
}
