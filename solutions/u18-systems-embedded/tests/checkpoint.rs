use u18_systems_embedded::*;

#[test]
fn layout_matches() {
    assert_eq!(header_layout(), (8, 0, 2, 4));
}

#[test]
fn fixed_capacity() {
    assert_eq!(collect_frame(&[1, 2, 3]).unwrap(), vec![1, 2, 3]);
    assert_eq!(collect_frame(&[7u8; 65]), Err(7));
    let full = collect_frame(&[9u8; 64]).unwrap();
    assert_eq!(full.len(), 64);
}
