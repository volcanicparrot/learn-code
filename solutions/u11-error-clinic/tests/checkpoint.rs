use u11_error_clinic::*;

#[test]
fn copies_out() {
    let p = Point {
        name: "ada".into(),
        x: 42,
    };
    let (n, x) = copy_out(&p);
    assert_eq!(n, "ada");
    assert_eq!(x, 42);
    assert_eq!(p.name, "ada"); // original untouched
}

#[test]
fn picks_longer() {
    assert_eq!(pick("longer", "s"), "longer");
    assert_eq!(pick("a", "bbb"), "bbb");
}

#[test]
fn bangs() {
    let mut s = String::from("hi");
    push_bang(&mut s);
    assert_eq!(s, "hi!");
}

#[test]
fn len_then_push() {
    let mut v = vec!["hello".to_string(), "x".to_string()];
    let n = first_len_then_push(&mut v);
    assert_eq!(n, 5);
    assert_eq!(v.len(), 3);
    assert_eq!(v[2], "c");
}
