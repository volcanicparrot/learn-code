//! Worked solutions for exercises/u09-operators-patterns.

pub fn shl_masked(x: u8, amount: u32) -> u8 {
    x.wrapping_shl(amount) // amount masked to 3 bits for u8: 8 -> 0
}

pub fn sar(x: i32, amount: u32) -> i32 {
    x >> amount // arithmetic on signed types
}

pub fn f_to_u8(x: f64) -> u8 {
    x as u8 // saturates; NaN -> 0
}

pub fn i_to_u8(x: i32) -> u8 {
    x as u8 // truncates low 8 bits
}

pub fn range_to_incl_end() -> i32 {
    let r: std::ops::RangeToInclusive<i32> = ..=5;
    r.end
}

pub fn in_float_range(x: f64) -> bool {
    (1.0f64..=5.0).contains(&x) // PartialOrd only — NaN -> false
}
