//! Unit 16 exercise stubs — fixed-point core (16.11, the verified lesson).
//! Crate lessons (ndarray/nalgebra/statrs/linfa) run in companions/data.
//! Run: cargo test --manifest-path exercises/u16-data-ml/Cargo.toml

pub const SCALE: i64 = 10_000;

/// 16.11: parse "12.5" -> Some(125000); "-1.5" -> Some(-15000).
/// Sign applies to the WHOLE magnitude; frac truncates explicitly past 4
/// digits (decide truncation vs rounding — here: truncate + note);
/// checked arithmetic only (overflow -> None, never panic/wrap).
pub fn to_fixed(s: &str) -> Option<i64> {
    todo!("16.11 sign-correct checked fixed point")
}

/// 16.11: add two scaled values with checked_add (None on overflow).
pub fn add_fixed(a: i64, b: i64) -> Option<i64> {
    todo!("16.11 checked_add")
}
