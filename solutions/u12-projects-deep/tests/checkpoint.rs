use u12_projects_deep::*;

#[test]
fn bank_happy_and_guards() {
    let mut a = Account::new("ada");
    let mut b = Account::new("alan");
    a.deposit(1000).unwrap();
    a.transfer(&mut b, 250).unwrap();
    assert_eq!((a.cents, b.cents), (750, 250));

    assert_eq!(a.deposit(-5), Err(BankErr::BadAmount(-5)));
    assert!(a.withdraw(9999).is_err());
    assert_eq!(a.cents, 750); // failed ops changed nothing
}

#[test]
fn transfer_overflow_is_atomic() {
    let mut a = Account::new("ada");
    let mut b = Account::new("alan");
    a.cents = 100;
    b.cents = i64::MAX;
    assert!(a.transfer(&mut b, 50).is_err());
    assert_eq!(a.cents, 100, "debit must NOT happen when credit overflows");
    assert_eq!(b.cents, i64::MAX);
}

#[test]
fn wc_counts() {
    assert_eq!(wc("the quick brown fox\njumps over"), (6, 30));
    assert_eq!(wc("héllo wörld"), (2, 11));
}
