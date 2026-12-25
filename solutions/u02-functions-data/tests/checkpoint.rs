use u02_functions_data::*;

#[test]
fn shout_cases() {
    assert_eq!(shout("rust"), "RUST");
    assert_eq!(shout(""), "");
}

#[test]
fn slice_total() {
    assert_eq!(total_slice(&[10, 20, 12]), 42);
    assert_eq!(total_slice(&[]), 0);
    let v = vec![1, 2, 3, 4];
    assert_eq!(total_slice(&v[1..3]), 5);
}

#[test]
fn dedup_sorted() {
    assert_eq!(sorted_dedup(vec![3, 1, 2, 1, 3]), vec![1, 2, 3]);
    assert_eq!(sorted_dedup(vec![]), Vec::<i32>::new());
}

#[test]
fn safe_reads() {
    let v = vec![10, 20, 30];
    assert_eq!(safe_at(&v, 1), 20);
    assert_eq!(safe_at(&v, 99), -1);
}

#[test]
fn counts() {
    assert_eq!(word_count("rust std rust iter rust", "rust"), 3);
    assert_eq!(word_count("rust std rust iter rust", "std"), 1);
    assert_eq!(word_count("rust std rust iter rust", "cargo"), 0);
    assert_eq!(word_count("", "rust"), 0);
}

#[test]
fn options() {
    assert_eq!(find_user(1), Some("ada"));
    assert_eq!(find_user(2), Some("alan"));
    assert_eq!(find_user(9), None);
    assert_eq!(find_user(9).unwrap_or("nobody"), "nobody");
    let up = find_user(1).map(|s| s.to_uppercase());
    assert_eq!(up.as_deref(), Some("ADA"));
}

#[test]
fn fn_pointer_twice() {
    fn add_one(x: i32) -> i32 {
        x + 1
    }
    assert_eq!(apply_twice(add_one, 40), 42);
}

#[test]
fn ages() {
    let mut u = User {
        name: "Ada".into(),
        age: 36,
        active: true,
    };
    birthday(&mut u);
    assert_eq!(
        u,
        User {
            name: "Ada".into(),
            age: 37,
            active: true
        }
    );
}
