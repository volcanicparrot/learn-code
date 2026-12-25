//! Unit 10 exercise stubs — stdlib tour core (collections, env, paths, time).
//! Run: cargo test --manifest-path exercises/u10-stdlib-tour/Cargo.toml

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// 10.1: BTreeMap keeps keys sorted — insert out of order, return keys sorted.
pub fn sorted_keys() -> Vec<i32> {
    todo!("10.1 BTreeMap order")
}

/// 10.1: HashMap lookup miss must NOT panic — use .get().copied().unwrap_or(0).
pub fn score_or_zero(m: &HashMap<&str, u32>, key: &str) -> u32 {
    todo!("10.1 safe get")
}

/// 10.3: PathBuf::push with an ABSOLUTE fragment REPLACES the path —
/// strip leading '/' (and '\' on Windows) so fragments always append relative.
pub fn append_relative(base: &str, frag: &str) -> PathBuf {
    todo!("10.3 rooted push trap")
}

/// 10.6: Duration checked arithmetic: 90s * 2 = 180s; overflow -> None path
/// via checked_mul. Return total seconds as u64 (0 if overflow).
pub fn doubled_secs(secs: u64) -> u64 {
    todo!("10.6 checked_mul")
}
