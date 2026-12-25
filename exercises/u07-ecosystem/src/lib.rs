//! Unit 7 exercise stubs — std-only core (7.11 debugging, 7.12 refactor).
//! Crate-backed lessons (serde/clap/tracing at 7.1–7.6, proptest/Criterion
//! at 7.7/7.9) live in companions/ — run those tests too.
//! Run: cargo test --manifest-path exercises/u07-ecosystem/Cargo.toml

/// 7.11: trim, parse u32, convert u16 — None on any failure. No dbg!,
/// no unwrap; use `?` with Option.
pub fn parse_port(s: &str) -> Option<u16> {
    todo!("7.11 parse chain")
}

/// 7.12: 8.25% tax that cannot overflow for any i64 price.
/// Use an i128 intermediate; 10_000 -> 10825.
pub fn total_with_tax(price_cents: i64) -> i64 {
    todo!("7.12 i128 intermediate")
}

/// 7.12 refactor drill: extract so main stays one line — price->tax->total
/// already factored; your version should match total_with_tax exactly,
/// including negatives rounding toward zero (plain / on i128).
pub fn tax_only(price_cents: i64) -> i64 {
    todo!("7.12 extracted helper")
}
