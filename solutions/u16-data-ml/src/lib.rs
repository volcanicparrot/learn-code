//! Worked solutions for exercises/u16-data-ml.

pub const SCALE: i64 = 10_000;

pub fn to_fixed(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.')?;
    let sign: i64 = if int.starts_with('-') { -1 } else { 1 };
    let whole: i64 = int.trim_start_matches(['-', '+']).parse().ok()?;
    let f: String = format!("{frac:0<4}").chars().take(4).collect(); // truncate past 4 digits (explicit)
    let part: i64 = f.parse().ok()?;
    let magnitude = whole.checked_mul(SCALE)?.checked_add(part)?;
    Some(sign * magnitude)
}

pub fn add_fixed(a: i64, b: i64) -> Option<i64> {
    a.checked_add(b)
}
