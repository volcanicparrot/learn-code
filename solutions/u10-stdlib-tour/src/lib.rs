//! Worked solutions for exercises/u10-stdlib-tour.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::time::Duration;

pub fn sorted_keys() -> Vec<i32> {
    let mut m: BTreeMap<i32, ()> = BTreeMap::new();
    for k in [3, 1, 2] {
        m.insert(k, ());
    }
    m.keys().copied().collect()
}

pub fn score_or_zero(m: &HashMap<&str, u32>, key: &str) -> u32 {
    m.get(key).copied().unwrap_or(0)
}

pub fn append_relative(base: &str, frag: &str) -> PathBuf {
    let frag = frag.trim_start_matches(['/', '\\']);
    let mut p = PathBuf::from(base);
    p.push(frag);
    p
}

pub fn doubled_secs(secs: u64) -> u64 {
    Duration::from_secs(secs)
        .checked_mul(2)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
