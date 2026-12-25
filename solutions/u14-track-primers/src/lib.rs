//! Worked solutions for exercises/u14-track-primers.

pub fn count_marker(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0; // windows(0) would panic — guard first (18.9)
    }
    text.as_bytes()
        .windows(needle.len())
        .filter(|w| *w == needle.as_bytes())
        .count()
}

pub fn greet(name: &str) -> String {
    format!("hello, {name}")
}
