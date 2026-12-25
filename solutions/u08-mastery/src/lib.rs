//! Worked solutions for exercises/u08-mastery.

use std::fmt;

#[derive(Debug)]
pub enum StoreErr {
    Missing(String),
    Io(std::io::Error),
}

impl fmt::Display for StoreErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

pub trait Summarize {
    fn summary(&self) -> String;
}
