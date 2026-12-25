//! Worked solutions for exercises/u03-ownership.

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn push_bang(s: &mut String) {
    s.push('!');
}

pub fn shout_all(words: &mut Vec<String>) {
    for item in words.iter_mut() {
        item.push_str("!");
    }
}

pub fn remember_then_clear(s: &mut String) -> usize {
    let n = s[..5].len(); // Copy (usize) out FIRST — borrow ends here
    s.clear();
    n
}

pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

pub fn stats(text: &str) -> (usize, usize, usize) {
    let words = text.split_whitespace().count();
    let lines = if text.is_empty() { 0 } else { text.lines().count() };
    let chars = text.chars().count();
    (words, lines, chars)
}

pub fn describe_first(words: &[&str]) -> String {
    let Some(first) = words.first() else {
        return "no words".to_string();
    };
    format!("first: {first}")
}
