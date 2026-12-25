//! Unit 3 exercise stubs — Ownership (3.1–3.20).
//! Run: cargo test --manifest-path exercises/u03-ownership/Cargo.toml
//! Every E0502 you meet: fix it (scope / copy-out / index), never suppress.

/// 3.6: count words in a text you only peek at (&str param).
pub fn word_count(text: &str) -> usize {
    todo!("3.6 split_whitespace count")
}

/// 3.9: change-borrow — append '!' through &mut.
pub fn push_bang(s: &mut String) {
    todo!("3.9 &mut push")
}

/// 3.11: mutate every element in place with iter_mut (`item.push_str("!")`).
pub fn shout_all(words: &mut Vec<String>) {
    todo!("3.11 iter_mut")
}

/// 3.10 (the E0502 fix pattern): copy the first 5 bytes' LENGTH out first,
/// then clear the string, return the remembered length.
/// "hello world" -> 5 and s becomes "".
pub fn remember_then_clear(s: &mut String) -> usize {
    todo!("3.10 copy-out fix")
}

/// 3.14: the longer of two peeks; lifetime ties output to inputs.
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    todo!("3.14 explicit 'a")
}

/// 3.12: a PEEK at the first word — return a slice of the input
/// (split_whitespace().next() with unwrap_or("") fallback).
pub fn first_word(text: &str) -> &str {
    todo!("3.12 borrowed return")
}

/// 3.19/3.20 stats: (words, lines, chars). chars = text.chars().count().
pub fn stats(text: &str) -> (usize, usize, usize) {
    todo!("3.20 stats")
}

/// 3.19 let-else: `let Some(first) = words.first() else { return "no words" }`
/// then format!("first: {first}").
pub fn describe_first(words: &[&str]) -> String {
    todo!("3.19 let-else")
}
