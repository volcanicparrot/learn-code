//! Unit 5 exercise stubs — threads, channels, lazy futures (5.1–5.11, std-only core).
//! Run: cargo test --manifest-path exercises/u05-real-programs/Cargo.toml
//! (Tokio/async belongs to companions/async-web; this crate is the std core.)

use std::sync::mpsc;

/// 5.2/5.5: spawn a thread returning the sum 1..=n; join and return it.
pub fn thread_sum(n: i64) -> i64 {
    todo!("5.2 spawn + join")
}

/// 5.6: send values over an mpsc channel from a spawned producer;
/// receive and sum all. Close = drop sender (receiver ends).
pub fn channel_sum(values: Vec<i64>) -> i64 {
    todo!("5.6 mpsc producer/consumer")
}

/// 5.4: shared counter via Arc<Mutex<i64>>: spawn 4 threads, each adds 25.
pub fn shared_counter() -> i64 {
    todo!("5.4 Arc<Mutex>")
}
