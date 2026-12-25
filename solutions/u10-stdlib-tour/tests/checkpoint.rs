use std::collections::HashMap;
use std::path::PathBuf;
use u10_stdlib_tour::*;

#[test]
fn btree_sorted() {
    assert_eq!(sorted_keys(), vec![1, 2, 3]);
}

#[test]
fn safe_scores() {
    let m: HashMap<&str, u32> = HashMap::from([("ada", 10), ("alan", 8)]);
    assert_eq!(score_or_zero(&m, "ada"), 10);
    assert_eq!(score_or_zero(&m, "grace"), 0);
}

#[test]
fn relative_append() {
    assert_eq!(
        append_relative("reports", "/abs/path"),
        PathBuf::from("reports/abs/path")
    );
    assert_eq!(
        append_relative("reports", "plain.txt"),
        PathBuf::from("reports/plain.txt")
    );
}

#[test]
fn duration_double() {
    assert_eq!(doubled_secs(90), 180);
    assert_eq!(doubled_secs(u64::MAX), 0); // checked_mul None -> 0, no panic
}
