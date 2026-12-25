//! Worked solutions for exercises/u05-real-programs.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};

pub fn thread_sum(n: i64) -> i64 {
    let handle = std::thread::spawn(move || (1..=n).sum::<i64>());
    handle.join().expect("worker panicked")
}

pub fn channel_sum(values: Vec<i64>) -> i64 {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for v in values {
            let _ = tx.send(v);
        }
    });
    rx.iter().sum()
}

pub fn shared_counter() -> i64 {
    let counter = Arc::new(Mutex::new(0i64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            *c.lock().expect("poisoned") += 25;
        }));
    }
    for h in handles {
        h.join().expect("worker panicked");
    }
    *counter.lock().expect("poisoned")
}
