use u07_ecosystem::*;

#[test]
fn port_parse() {
    assert_eq!(parse_port(" 8080"), Some(8080));
    assert_eq!(parse_port("99999"), None);
    assert_eq!(parse_port("abc"), None);
    assert_eq!(parse_port(""), None);
}

#[test]
fn tax_cases() {
    assert_eq!(total_with_tax(10_000), 10825);
    assert_eq!(total_with_tax(0), 0);
    assert_eq!(total_with_tax(-10_000), -10825);
    // overflow-proof spot check (would panic/wrap in i64 naive form):
    let big = total_with_tax(i64::MAX / 2);
    assert!(big > i64::MAX / 2);
}

#[test]
fn tax_split() {
    assert_eq!(tax_only(10_000), 825);
    assert_eq!(total_with_tax(12345) - 12345, tax_only(12345));
}
