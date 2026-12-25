//! Unit 11 exercise stubs — error-clinic fixes (11.1–11.6).
//! Each stub names the error it teaches. Run:
//!   cargo test --manifest-path exercises/u11-error-clinic/Cargo.toml

pub struct Point {
    pub name: String,
    pub x: i32,
}

/// 11.1 E0507 fix: Copy field copies OUT of a borrow (match ergonomics);
/// non-Copy field clones. Return both.
pub fn copy_out(p: &Point) -> (String, i32) {
    todo!("11.1 clone + copy-out")
}

/// 11.3 E0106 fix: the longer of two &str with explicit shared lifetime.
pub fn pick<'a>(x: &'a str, y: &'a str) -> &'a str {
    todo!("11.3 lifetime annotation")
}

/// 11.5 E0596 fix: binding must be mut to borrow mutably.
pub fn push_bang(s: &mut String) {
    todo!("11.5 &mut binding")
}

/// 11.6 E0502 fix pattern: copy the looked-up NUMBER out, then mutate —
/// never hold the slice across push.
pub fn first_len_then_push(v: &mut Vec<String>) -> usize {
    todo!("11.6 copy-out fix")
}
