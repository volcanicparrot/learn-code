use tools::total_with_tax;

#[test]
fn snapshot_output() {
    insta::assert_debug_snapshot!(vec!["a", "bb", "ccc"]);
}

#[test]
fn tax_snapshot() {
    insta::assert_snapshot!(total_with_tax(10_000).to_string());
}
