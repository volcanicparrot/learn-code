use u16_data_ml::*;

#[test]
fn fixed_parse() {
    assert_eq!(to_fixed("12.5"), Some(125000));
    assert_eq!(to_fixed("-1.5"), Some(-15000));
    assert_eq!(to_fixed("0.0001"), Some(1));
    assert_eq!(to_fixed("abc"), None);
    assert_eq!(to_fixed("999999999999999999.5"), None); // checked, no panic
}

#[test]
fn fixed_add() {
    assert_eq!(add_fixed(125000, 25000), Some(150000));
    assert_eq!(add_fixed(i64::MAX, 1), None);
}
