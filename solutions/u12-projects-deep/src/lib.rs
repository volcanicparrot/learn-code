//! Worked solutions for exercises/u12-projects-deep.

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
        if amt <= 0 {
            return Err(BankErr::BadAmount(amt));
        }
        self.cents = self
            .cents
            .checked_add(amt)
            .ok_or(BankErr::BadAmount(amt))?;
        Ok(())
    }

    pub fn withdraw(&mut self, amt: i64) -> Result<(), BankErr> {
        if amt <= 0 {
            return Err(BankErr::BadAmount(amt));
        }
        if amt > self.cents {
            return Err(BankErr::Insufficient {
                have: self.cents,
                want: amt,
            });
        }
        self.cents -= amt;
        Ok(())
    }

    pub fn transfer(&mut self, to: &mut Account, amt: i64) -> Result<(), BankErr> {
        if amt <= 0 {
            return Err(BankErr::BadAmount(amt));
        }
        if amt > self.cents {
            return Err(BankErr::Insufficient {
                have: self.cents,
                want: amt,
            });
        }
        // Pre-flight credit BEFORE debiting (naive order breaks atomicity on overflow).
        to.cents = to
            .cents
            .checked_add(amt)
            .ok_or(BankErr::BadAmount(amt))?;
        self.cents -= amt;
        Ok(())
    }
}

pub fn wc(text: &str) -> (usize, usize) {
    (text.split_whitespace().count(), text.chars().count())
}
