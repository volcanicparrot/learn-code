//! Unit 8 exercise stubs — error architecture + trait design (8.5–8.7, std-only).
//! Run: cargo test --manifest-path exercises/u08-mastery/Cargo.toml

use std::fmt;

/// 8.5: typed error with Display + Error + source() chain.
/// Variants: Missing(String) display "not found: {0}";
/// Io(std::io::Error) display "io: {0}", source() = the inner error.
/// Plus: `impl From<std::io::Error>` so `?` converts (3-line impl, 13.6).
#[derive(Debug)]
pub enum StoreErr {
    Missing(String),
    Io(std::io::Error),
}

impl fmt::Display for StoreErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("8.5 Display")
    }
}

impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        todo!("8.5 source")
    }
}

impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self {
        todo!("13.6 From impl")
    }
}

/// 8.7: sealed-trait shape — a trait downstream crates cannot impl.
/// Keep it simple: pub trait with a private supertrait bound is the pattern;
/// here just implement render_len for a slice consumer.
pub trait Summarize {
    fn summary(&self) -> String;
}
