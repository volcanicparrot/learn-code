//! Unit 2 exercise stubs — Functions & Data (2.1–2.22).
//! Run: cargo test --manifest-path exercises/u02-functions-data/Cargo.toml

/// 2.6/2.7: uppercase a `&str` into a NEW owned String.
pub fn shout(s: &str) -> String {
    todo!("2.6 literals, 2.7 String")
}

/// 2.14: sum a slice window `&[i32]` (accept the slice, not &Vec).
pub fn total_slice(xs: &[i32]) -> i32 {
    todo!("2.14 slices")
}

/// 2.13: sort then dedup. Input may be unsorted with repeats.
pub fn sorted_dedup(mut v: Vec<i32>) -> Vec<i32> {
    todo!("2.13 sort + dedup")
}

/// 2.12: safe read — value at i, or -1. Use get/copied/unwrap_or (no panic).
pub fn safe_at(v: &[i32], i: usize) -> i32 {
    todo!("2.12 .get")
}

use std::collections::HashMap;

/// 2.15/2.16: count occurrences of `word` in `text` — build the map with
/// the Entry API (`entry(..).or_insert(0)`), then read via `.get`.
pub fn word_count(text: &str, word: &str) -> usize {
    todo!("2.16 entry API")
}

/// 2.18: 1->Some("ada"), 2->Some("alan"), anything else -> None.
pub fn find_user(id: u32) -> Option<&'static str> {
    todo!("2.18 Option match")
}

/// 2.4: apply a function pointer twice: f(f(x)).
pub fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    todo!("2.4 fn pointers")
}

#[derive(Debug, PartialEq)]
pub struct User {
    pub name: String,
    pub age: u32,
    pub active: bool,
}

/// 2.22: plain function (not a method) that ages the user by 1.
pub fn birthday(u: &mut User) {
    todo!("2.22 &mut struct field")
}
