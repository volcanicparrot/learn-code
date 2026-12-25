use u01_foundations::*;

#[test]
fn score_shadowed() {
    assert_eq!(final_score(), 30);
}

#[test]
fn labels() {
    assert_eq!(score_label(21), "rich");
    assert_eq!(score_label(20), "poor");
    assert_eq!(score_label(-5), "poor");
}

#[test]
fn digits() {
    assert_eq!(digits_string(), "012");
}

#[test]
fn break_val() {
    assert_eq!(break_value(), 30);
}

#[test]
fn parse_cases() {
    assert_eq!(parse_trim(" 42\n"), Some(42));
    assert_eq!(parse_trim("nope"), None);
    assert_eq!(parse_trim(""), None);
    assert_eq!(parse_trim("99999999999999999999"), None);
}

#[test]
fn classify_cases() {
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(2), "low");
    assert_eq!(classify(7), "mid");
    assert_eq!(classify(15), "teens-ish");
    assert_eq!(classify(-1), "negative");
    assert_eq!(classify(99), "other");
}

#[test]
fn safe_add_cases() {
    assert_eq!(safe_add_bytes(250, 10), None);
    assert_eq!(safe_add_bytes(1, 2), Some(3));
}

#[test]
fn line_counts() {
    assert_eq!(count_lines("a\nb\nc"), 3);
    assert_eq!(count_lines(""), 0);
    assert_eq!(count_lines("one"), 1);
}
