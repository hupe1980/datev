//! Turnover per account: what DATEV posts.

mod common;

use common::{batch, date};
use datev::{Amount, Batch, Booking, Currency, ErrorKind, Turnover};

const SAMPLE: &[u8] = include_bytes!("data/EXTF_Buchungsstapel.csv");

#[test]
fn debit_and_credit_post_to_both_accounts() {
    let mut batch = batch();
    let day = date(2028, 2, 3);
    batch.push(Booking::debit(10001, 8400, Amount::cents(11_900), day)).unwrap();
    batch.push(Booking::credit(10001, 1200, Amount::cents(11_900), day)).unwrap();
    let t = batch.turnover().unwrap();
    assert_eq!(t[&10001], Turnover { debit: 11_900, credit: 11_900 });
    assert_eq!(t[&10001].balance(), 0);
    assert_eq!(t[&8400], Turnover { debit: 0, credit: 11_900 });
    assert_eq!(t[&1200], Turnover { debit: 11_900, credit: 0 });
}

#[test]
fn a_generalumkehr_nets_the_original_to_zero_on_the_same_sides() {
    let mut batch = batch();
    let day = date(2028, 2, 3);
    batch.push(Booking::debit(10001, 8400, Amount::cents(5_000), day)).unwrap();
    batch.push(Booking::credit(10001, 8400, Amount::cents(5_000), day).with_reversal()).unwrap();
    let t = batch.turnover().unwrap();
    assert_eq!(t[&10001], Turnover::default());
    assert_eq!(t[&8400], Turnover::default());
}

#[test]
fn foreign_currency_counts_with_its_basis_umsatz() {
    let gbp = Currency::new("GBP").unwrap();
    let day = date(2028, 2, 3);
    let mut batch = batch();
    batch
        .push(
            Booking::debit(10001, 8400, Amount::cents(11_900), day)
                .with_currency(gbp)
                .set(4, "0,830000")
                .set(5, "143,37")
                .set(6, "EUR"),
        )
        .unwrap();
    batch.push(Booking::debit(10001, 8400, Amount::cents(100), day).with_currency(Currency::EUR)).unwrap();
    assert_eq!(batch.turnover().unwrap()[&10001].debit, 14_337 + 100);

    batch.push(Booking::debit(10001, 8400, Amount::cents(1), day).with_currency(gbp)).unwrap();
    let error = batch.turnover().unwrap_err();
    assert_eq!((error.line(), error.kind()), (Some(5), &ErrorKind::ForeignWithoutBase));
}

#[test]
fn datevs_sample_balances() {
    let t = Batch::read(SAMPLE).unwrap().turnover().unwrap();
    let debit: i64 = t.values().map(|t| t.debit).sum();
    let credit: i64 = t.values().map(|t| t.credit).sum();
    assert_eq!(debit, credit);
    assert!(debit > 0);
}
