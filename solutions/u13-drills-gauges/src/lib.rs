//! Worked solutions for exercises/u13-drills-gauges.

use std::sync::{Arc, Mutex};

pub fn drop_order() -> Vec<&'static str> {
    let log = Arc::new(Mutex::new(Vec::new()));
    {
        let _a = Guard("A", Arc::clone(&log));
        let _b = Guard("B", Arc::clone(&log));
        let _c = Guard("C", Arc::clone(&log));
    } // drops run here: C, B, A (reverse declaration order)
    let out = log.lock().expect("poisoned").clone();
    out
}

pub struct Guard(pub &'static str, pub Arc<Mutex<Vec<&'static str>>>);
impl Drop for Guard {
    fn drop(&mut self) {
        self.1.lock().expect("poisoned").push(self.0);
    }
}

#[derive(Debug)]
pub enum StoreErr {
    Missing(String),
    Io(std::io::Error),
}

impl std::fmt::Display for StoreErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreErr::Missing(p) => write!(f, "not found: {p}"),
            StoreErr::Io(e) => write!(f, "io: {e}"),
        }
    }
}

impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreErr::Io(e) => Some(e),
            StoreErr::Missing(_) => None,
        }
    }
}

impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self {
        StoreErr::Io(e)
    }
}
