//! Unit 12 exercise stubs — bank invariants + wc core (12.6, 12.8).
//! Run: cargo test --manifest-path exercises/u12-projects-deep/Cargo.toml

#[derive(Debug, PartialEq)]
pub enum BankErr {
    Insufficient { have: i64, want: i64 },
    BadAmount(i64),
}

#[derive(Debug)]
pub struct Account {
    pub owner: String,
    pub cents: i64,
}

impl Account {
    pub fn new(owner: &str) -> Self {
        Self {
            owner: owner.into(),
            cents: 0,
        }
    }

    pub fn deposit(&mut self, amt: i64) -> Result<(), BankErr> {
        todo!("12.6 deposit guard")
    }

    pub fn withdraw(&mut self, amt: i64) -> Result<(), BankErr> {
        todo!("12.6 withdraw guard")
    }

    /// transfer must be atomic-or-nothing INCLUDING overflow:
    /// pre-flight both sides (checked_add on credit) BEFORE debiting.
    pub fn transfer(&mut self, to: &mut Account, amt: i64) -> Result<(), BankErr> {
        todo!("12.6 pre-flight checked transfer")
    }
}

/// 12.8 wc core: (words, chars-as-chars().count()).
pub fn wc(text: &str) -> (usize, usize) {
    todo!("12.8 split_whitespace + chars count")
}
