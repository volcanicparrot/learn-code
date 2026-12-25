//! Unit 13 exercise stubs — the gauntlet as code (13.3, 13.6).
//! Predict-first: write your prediction in the comment, THEN implement.
//! Run: cargo test --manifest-path exercises/u13-drills-gauges/Cargo.toml

/// 13.3 Q: drop order for three nested guards declared A, B, C.
/// Predict: C, B, A (reverse declaration). Implement drop recorder.
pub fn drop_order() -> Vec<&'static str> {
    todo!("13.3 reverse drop order")
}

pub struct Guard(pub &'static str, pub std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>);
impl Drop for Guard {
    fn drop(&mut self) {
        todo!("13.3 record drop")
    }
}

/// 13.6: typed error + From so `?` converts io errors (3-line impl).
#[derive(Debug)]
pub enum StoreErr {
    Missing(String),
    Io(std::io::Error),
}

impl std::fmt::Display for StoreErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("13.6 Display")
    }
}

impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        todo!("13.6 source")
    }
}

impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self {
        todo!("13.6 From")
    }
}
