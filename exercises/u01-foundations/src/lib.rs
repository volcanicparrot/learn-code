//! Unit 1 exercise stubs. Every function is `todo!()` — your job is to
//! replace each body using ONLY Unit 1 lessons (1.1–1.23). Run:
//!   cargo test --manifest-path exercises/u01-foundations/Cargo.toml

/// 1.13/1.4/1.5: start `coins = 10`, add 5 with `+=`, then SHADOW with
/// `coins * 2` (a second `let`, new box). Return the final value.
pub fn final_score() -> i64 {
    todo!("1.4 mut box, 1.5 shadowing")
}

/// 1.16: return "rich" if score > 20 else "poor", as an `if` expression.
pub fn score_label(score: i64) -> &'static str {
    todo!("1.16 if-expression")
}

/// 1.22: loop `for i in 0..3`, push each digit's text; result "012".
pub fn digits_string() -> String {
    todo!("1.22 for range")
}

/// 1.20: `loop` with a counter; at n == 3, `break n * 10;` — the break
/// VALUE is the return. Expected: 30.
pub fn break_value() -> i64 {
    todo!("1.20 loop break value")
}

/// 1.13–1.15: trim, then parse as u32. Success -> Some(n), else None.
/// Use `.ok()` to bridge Result -> Option (preview of 2.18).
pub fn parse_trim(s: &str) -> Option<u32> {
    todo!("1.15 trim + parse")
}

/// 1.17/1.18: match with or-patterns, a range, an `@` binding, a guard.
/// Arms: 0->"zero", 1|2|3->"low", 4..=9->"mid", 10..=19 (bind n)->"teens-ish",
/// x if x < 0 ->"negative", _->"other".
pub fn classify(n: i32) -> &'static str {
    todo!("1.17 match, 1.18 patterns")
}

/// 1.12: checked_add — Some(sum) or None on overflow. Never panics.
pub fn safe_add_bytes(a: u8, b: u8) -> Option<u8> {
    todo!("1.12 checked_add")
}

/// 1.14-ready: count lines without panicking on empty text.
/// "a\nb\nc" -> 3, "" -> 0. (`str::lines` is allowed; or count '\n' + 1
/// with the empty-string guard.)
pub fn count_lines(text: &str) -> usize {
    todo!("1.14 lines")
}
