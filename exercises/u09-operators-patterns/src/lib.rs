//! Unit 9 exercise stubs — shifts, casts, ranges, patterns (9.1–9.12).
//! Run: cargo test --manifest-path exercises/u09-operators-patterns/Cargo.toml

/// 9.2: overshift in release MASKS the amount: 1u8 << 8 == 1.
/// Implement manually: shift by (amount % 8) for u8.
pub fn shl_masked(x: u8, amount: u32) -> u8 {
    todo!("9.2 wrapping_shl")
}

/// 9.2: arithmetic right shift on signed: -16i32 >> 2 == -4.
pub fn sar(x: i32, amount: u32) -> i32 {
    todo!("9.2 arithmetic shift")
}

/// 9.7: float->int `as` SATURATES (NaN -> 0): -1.5f64 as u8 == 0,
/// 300.0f64 as u8 == 255. Match that with `as`.
pub fn f_to_u8(x: f64) -> u8 {
    todo!("9.7 saturating cast")
}

/// 9.7: int->int `as` truncates low bits: -1i32 as u8 == 255.
pub fn i_to_u8(x: i32) -> u8 {
    todo!("9.7 truncating cast")
}

/// 9.5: build RangeToInclusive explicitly: `let r: RangeToInclusive<i32> = ..=5;`
/// exists as a TYPE. Return its end.
pub fn range_to_incl_end() -> i32 {
    todo!("9.5 RangeToInclusive")
}

/// 9.3: ranges with PartialOrd — float ranges work; NaN is contained nowhere.
pub fn in_float_range(x: f64) -> bool {
    todo!("9.3 contains + NaN")
}
