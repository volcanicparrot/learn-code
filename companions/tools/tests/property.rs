use proptest::prelude::*;
use tools::{add, total_with_tax};

proptest! {
    #[test]
    fn add_commutes(left: u64, right: u64) {
        prop_assert_eq!(add(left, right), add(right, left));
    }

    #[test]
    fn tax_is_monotonic(price: i64) {
        prop_assume!(price >= 0 && price < 1_000_000);
        prop_assert!(total_with_tax(price) >= price);
    }
}
