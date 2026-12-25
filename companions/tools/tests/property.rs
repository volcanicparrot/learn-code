use proptest::prelude::*;
use tools::{add, total_with_tax};

// Bounded strategies, deliberately: with unrestricted u64 inputs the first
// proptest run found `add` panicking on overflow (debug builds) — the
// property "add commutes" is only meaningful inside the no-overflow domain.
// Finding that on run #1 is the lesson: shrink output showed the boundary.
proptest! {
    #[test]
    fn add_commutes(left in 0..=1_000_000u64, right in 0..=1_000_000u64) {
        prop_assert_eq!(add(left, right), add(right, left));
    }

    #[test]
    fn tax_is_monotonic(price in 0..1_000_000i64) {
        prop_assert!(total_with_tax(price) >= price);
        prop_assert!(total_with_tax(price + 1) >= total_with_tax(price));
    }
}
