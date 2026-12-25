use u13_drills_gauges::*;

#[test]
fn drops_reverse() {
    assert_eq!(drop_order(), vec!["C", "B", "A"]);
}

#[test]
fn error_chain() {
    fn read_it() -> Result<String, StoreErr> {
        Ok(std::fs::read_to_string("nope-xyz.txt")?)
    }
    let e = read_it().unwrap_err();
    assert!(e.to_string().starts_with("io:"));
    assert!(std::error::Error::source(&e).is_some());
}
