//! Worked solutions for exercises/u07-ecosystem.

pub fn parse_port(s: &str) -> Option<u16> {
    let n: u32 = s.trim().parse().ok()?;
    u16::try_from(n).ok()
}

pub fn total_with_tax(price_cents: i64) -> i64 {
    (price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64
}

pub fn tax_only(price_cents: i64) -> i64 {
    ((price_cents as i128 * 825) / 10_000) as i64
}
