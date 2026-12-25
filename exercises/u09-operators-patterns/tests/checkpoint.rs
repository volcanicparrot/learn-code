use u09_operators_patterns::*;

#[test]
fn shifts() {
    assert_eq!(shl_masked(1, 8), 1);
    assert_eq!(shl_masked(1, 9), 2);
    assert_eq!(sar(-16, 2), -4);
    assert_eq!(sar(16, 2), 4);
}

#[test]
fn casts() {
    assert_eq!(f_to_u8(-1.5), 0);
    assert_eq!(f_to_u8(300.0), 255);
    assert_eq!(f_to_u8(f64::NAN), 0);
    assert_eq!(f_to_u8(42.9), 42);
    assert_eq!(i_to_u8(-1), 255);
    assert_eq!(i_to_u8(300), 44);
}

#[test]
fn ranges() {
    assert_eq!(range_to_incl_end(), 5);
    assert!(in_float_range(3.0));
    assert!(!in_float_range(f64::NAN));
    assert!(!in_float_range(99.0));
}
