use u14_track_primers::*;

#[test]
fn markers() {
    assert_eq!(count_marker("ok ERR fine ERR!", "ERR"), 2);
    assert_eq!(count_marker("anything", ""), 0); // must NOT panic
    assert_eq!(count_marker("aaaa", "aa"), 3); // overlapping windows
}

#[test]
fn pure_greet() {
    assert_eq!(greet("killywilly"), "hello, killywilly");
}
