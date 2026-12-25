//! Worked solutions for exercises/u02-functions-data.

pub fn shout(s: &str) -> String {
    s.to_uppercase()
}

pub fn total_slice(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn sorted_dedup(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v.dedup();
    v
}

pub fn safe_at(v: &[i32], i: usize) -> i32 {
    v.get(i).copied().unwrap_or(-1)
}

use std::collections::HashMap;

pub fn word_count(text: &str, word: &str) -> usize {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    counts.get(word).copied().unwrap_or(0) as usize
}

pub fn find_user(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("ada"),
        2 => Some("alan"),
        _ => None,
    }
}

pub fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

#[derive(Debug, PartialEq)]
pub struct User {
    pub name: String,
    pub age: u32,
    pub active: bool,
}

pub fn birthday(u: &mut User) {
    u.age += 1;
}
