use rust_low_level::layout::of;
#[test]
fn layout_observes_nonzero_alignment() {
    let layout = of::<u32>();
    assert_eq!(layout.size, 4);
    assert!(layout.alignment > 0);
}
