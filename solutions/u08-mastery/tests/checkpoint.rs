use std::error::Error as _;
use u08_mastery::StoreErr;

#[test]
fn display_and_source() {
    let m = StoreErr::Missing("x.txt".into());
    assert_eq!(m.to_string(), "not found: x.txt");
    assert!(m.source().is_none());

    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "gone");
    let wrapped: StoreErr = io_err.into();
    assert!(wrapped.to_string().starts_with("io:"));
    assert!(wrapped.source().is_some(), "source chain must reach the io error");
}

#[test]
fn question_mark_converts() {
    fn try_read() -> Result<String, StoreErr> {
        let _data = std::fs::read_to_string("definitely-missing-file-xyz.txt")?;
        Ok(String::new())
    }
    let err = try_read().unwrap_err();
    assert!(matches!(err, StoreErr::Io(_)));
}
