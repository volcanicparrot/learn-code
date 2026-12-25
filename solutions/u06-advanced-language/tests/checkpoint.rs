use u06_advanced_language::*;

#[test]
fn raw_read() {
    let s = Slot { v: 7 };
    assert_eq!(read_slot(&raw const s), 7);
}

#[test]
fn renders() {
    let a = Label("alpha".into());
    let b = Label("beta".into());
    let items: Vec<&dyn Render> = vec![&a, &b];
    assert_eq!(render_all(&items), vec!["alpha".to_string(), "beta".to_string()]);
}
