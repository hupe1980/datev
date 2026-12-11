//! telco's synthetic month: read byte for byte, and rebuilt through the API with the same
//! field values (telco writes empty text fields bare, this crate `""`).

mod common;

use common::date;
use datev::{Amount, Batch, Booking, Client, Currency, Header, Lock, Period, Timestamp};

const TELCO: &[u8] = include_bytes!("data/telco_EXTF_example.csv");

#[test]
fn reads_and_writes_back_byte_for_byte() {
    let batch = Batch::read(TELCO).unwrap();
    assert_eq!(batch.bookings().len(), 5);
    assert_eq!(batch.to_bytes(), TELCO);
}

#[test]
fn rebuilt_through_the_api_has_the_same_values() {
    let header = Header::new(
        Client::new(12345, 1234),
        date(2026, 1, 1),
        4,
        Period::month(2026, 11).unwrap(),
        Lock::Final,
        Timestamp::new(date(2026, 12, 1), 0, 0, 0, 0).unwrap(),
    )
    .with_origin("RE")
    .with_exported_by("telco")
    .with_description("telco 2026-11");
    let mut batch = Batch::new(header).unwrap();
    let rows = [
        (10_000, 10001, 8000, 1, "8b7e4188d866b14f8a7964346fd2c8ff"),
        (1_900, 10001, 1776, 1, "8b7e4188d866b14f8a7964346fd2c8ff"),
        (2_000, 1200, 10001, 4, "fe37fed4a4ebcdac114abb4ee3455fba"),
        (10_000, 8000, 10001, 2, "85dfb7c5c3c42969efe5c5bf9b28aee2"),
        (1_900, 1776, 10001, 2, "85dfb7c5c3c42969efe5c5bf9b28aee2"),
    ];
    for (cents, account, contra, day, document) in rows {
        batch
            .push(
                Booking::debit(account, contra, Amount::cents(cents), date(2026, 11, day))
                    .with_currency(Currency::EUR)
                    .with_document(document),
            )
            .unwrap();
    }

    let theirs = Batch::read(TELCO).unwrap();
    for field in 1..=31 {
        assert_eq!(batch.header().get(field), theirs.header().get(field), "header field {field}");
    }
    assert_eq!(batch.bookings().len(), theirs.bookings().len());
    for (ours, theirs) in batch.bookings().iter().zip(theirs.bookings()) {
        for field in 1..=125 {
            assert_eq!(ours.get(field), theirs.get(field), "field {field}");
        }
        assert_eq!(ours.date(), theirs.date());
    }
}
