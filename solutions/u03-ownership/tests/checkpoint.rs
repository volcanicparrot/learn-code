use u03_ownership::*;

#[test]
fn borrow_counts() {
    let msg = String::from("hi there");
    assert_eq!(word_count(&msg), 2);
    assert_eq!(word_count(&msg), 2); // borrow leaves msg usable
}

#[test]
fn exclusive_push() {
    let mut s = String::from("hi");
    push_bang(&mut s);
    assert_eq!(s, "hi!");
}

#[test]
fn iter_mut_shout() {
    let mut v = vec!["a".to_string(), "b".to_string()];
    shout_all(&mut v);
    assert_eq!(v, vec!["a!".to_string(), "b!".to_string()]);
}

#[test]
fn copy_out_then_clear() {
    let mut s = String::from("hello world");
    assert_eq!(remember_then_clear(&mut s), 5);
    assert_eq!(s, "");
}

#[test]
fn longest_cases() {
    assert_eq!(longest("longer", "short"), "longer");
    assert_eq!(longest("a", "bbb"), "bbb");
}

#[test]
fn first_word_peek() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word(""), "");
}

#[test]
fn stats_cases() {
    assert_eq!(stats("the quick brown fox\njumps over"), (6, 2, 30));
    assert_eq!(stats(""), (0, 0, 0));
    assert_eq!(stats("héllo wörld"), (2, 1, 11));
}

#[test]
fn let_else_describe() {
    assert_eq!(describe_first(&["a", "b"]), "first: a");
    assert_eq!(describe_first(&[]), "no words");
}
