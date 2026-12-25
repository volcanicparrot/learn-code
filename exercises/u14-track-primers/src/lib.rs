//! Unit 14 exercise stubs — track shapes you CAN run std-only (14.7 mmap
//! read side via memmap2 lives in companions/async-web; here the std core).
//! Run: cargo test --manifest-path exercises/u14-track-primers/Cargo.toml

/// 14.7 std fallback: count needle occurrences in text windows —
/// guard the empty needle (windows(0) panics, 18.9).
pub fn count_marker(text: &str, needle: &str) -> usize {
    todo!("14.7 windows count + empty guard")
}

/// 14.10 pure-logic core (testable natively, DOM stays thin):
/// greet/slug helpers a wasm export would wrap verbatim.
pub fn greet(name: &str) -> String {
    todo!("14.10 pure greet")
}
