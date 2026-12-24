pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn total_with_tax(price_cents: i64) -> i64 {
    const TAX_NUM: i64 = 825;
    const TAX_DEN: i64 = 10_000;
    price_cents + price_cents * TAX_NUM / TAX_DEN
}
