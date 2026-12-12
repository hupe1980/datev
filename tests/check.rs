//! `Batch::check` answers as `push` would, field by field.

mod common;

use std::time::{Duration, Instant};

use common::{batch, booking, date};
use datev::{Amount, Batch, Booking, Client, ErrorKind, Header, Lock, Period, Timestamp};

const SAMPLE: &[u8] = include_bytes!("data/EXTF_Buchungsstapel.csv");
const TELCO: &[u8] = include_bytes!("data/telco_EXTF_example.csv");

/// Every value of DATEV's sample and telco's file, and values push refuses somewhere.
fn corpus() -> Vec<String> {
    let mut values: Vec<String> = [
        "",
        " ",
        "RE 17",
        "RE-17",
        "Übergabe 7",
        "ł",
        "€",
        "a\r\nb",
        "tab\there",
        "\"",
        "0",
        "00",
        "0,00",
        "1,5",
        "119,00",
        "1,234",
        "-1",
        "abc",
        "S",
        "H",
        "X",
        "EUR",
        "eur",
        "0,830000",
        "123456789012",
        "31022028",
        "29022028",
        "2902",
        "Müller GmbH",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    values.extend([
        "x".repeat(12),
        "x".repeat(13),
        "x".repeat(36),
        "x".repeat(37),
        "x".repeat(60),
        "x".repeat(61),
    ]);
    for bytes in [SAMPLE, TELCO] {
        for booking in Batch::read(bytes).unwrap().bookings() {
            values.extend((1..=125).filter_map(|f| booking.get(f)).map(str::to_owned));
        }
    }
    values.sort();
    values.dedup();
    values
}

/// What push says about `value` in `field` of an otherwise valid booking: `None` if pushed.
fn push(batch: &Batch, field: u8, value: &str) -> Option<(Option<u8>, ErrorKind)> {
    let mut booking = booking().set(field, value);
    // Leistungsdatum and Datum Zuord. Steuerperiode come together: give the partner a value.
    match field {
        _ if value.is_empty() => {}
        115 => booking = booking.set(116, "03022028"),
        116 => booking = booking.set(115, "03022028"),
        _ => {}
    }
    batch.clone().push(booking).err().map(|e| (e.field(), e.kind().clone()))
}

#[test]
fn check_agrees_with_push_on_every_field_and_value() {
    let batch = batch();
    let corpus = corpus();
    let mut compared = 0;
    for field in (1..=125u8).filter(|f| ![1, 2, 7, 8, 10].contains(f)) {
        for value in &corpus {
            let checked = batch.check(field, value).err().map(|e| (e.field(), e.kind().clone()));
            assert_eq!(checked, push(&batch, field, value), "field {field}, value {value:?}");
            compared += 1;
        }
    }
    assert!(compared > 10_000, "{compared}");
}

#[test]
fn check_agrees_with_push_on_the_constructors_fields() {
    let batch = batch();
    for account in [1, 1200, 10001, 99999, 100_000, 123_456] {
        let pushed = batch.clone().push(Booking::debit(account, 8400, Amount::cents(1), date(2028, 2, 3)));
        let checked = batch.check(7, &account.to_string());
        assert_eq!(checked.is_ok(), pushed.is_ok(), "{account}");
        if let (Err(c), Err(p)) = (checked, pushed) {
            assert_eq!((c.field(), c.kind()), (p.field(), p.kind()));
        }
    }
    for (day, text) in [(date(2028, 2, 1), "0102"), (date(2028, 2, 29), "2902"), (date(2028, 3, 1), "0103")] {
        let pushed = batch.clone().push(Booking::debit(1200, 8400, Amount::cents(1), day));
        assert_eq!(batch.check(10, text).is_ok(), pushed.is_ok(), "{text}");
    }
}

#[test]
fn belegfeld_1_fallback() {
    let batch = batch();
    let error = batch.check(11, "RE 17").unwrap_err();
    assert_eq!(error.to_string(), "field 11 (Belegfeld 1): ' ' at position 3 is not allowed here");
    assert_eq!(error.line(), None);
    assert!(batch.check(11, "RE-17").is_ok());
    let reference = "Übergabe 7";
    let document = if batch.check(11, reference).is_ok() { reference } else { "UE-7" };
    let mut batch = batch;
    batch.push(booking().with_document(document).with_text(reference)).unwrap();
}

#[test]
fn buchungstext_follows_the_batch_encoding() {
    let batch = batch();
    assert_eq!(batch.check(14, &"x".repeat(61)).unwrap_err().kind(), &ErrorKind::TooLong { max: 60 });
    assert_eq!(
        batch.check(14, "Rechnung ł").unwrap_err().kind(),
        &ErrorKind::Unencodable { ch: 'ł', position: 10 }
    );
    assert_eq!(batch.check(14, "a\r\nb").unwrap_err().kind(), &ErrorKind::ControlCharacter { position: 2 });
    assert!(batch.check(14, "Rechnung 17, Müller GmbH – 19 % €").is_ok());

    let mut utf8 = b"\xEF\xBB\xBF".to_vec();
    utf8.extend_from_slice(SAMPLE);
    let mut utf8 = Batch::read(&utf8).unwrap();
    assert!(utf8.check(14, "Rechnung ł").is_ok());
    let day = utf8.bookings()[0].date();
    utf8.push(Booking::debit(1200, 8400, Amount::cents(1), day).with_text("Rechnung ł")).unwrap();
}

#[test]
fn refusals_name_the_field_not_the_value() {
    let error = batch().check(14, "Müller GmbH, Kunde 4711\t").unwrap_err();
    let message = error.to_string();
    assert_eq!(message, "field 14 (Buchungstext): control character at position 24");
    assert!(!message.contains("Müller") && !message.contains("4711") && !message.contains("line"));
}

#[test]
fn a_huge_value_is_refused_quickly() {
    let batch = batch();
    let value = "x".repeat(10 << 20);
    let start = Instant::now();
    assert_eq!(batch.check(14, &value).unwrap_err().kind(), &ErrorKind::TooLong { max: 60 });
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn the_header_decides_accounts_and_dates() {
    let error = batch().check(7, "123456").unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::AccountLength { max: 5 });
    let five = Header::new(
        Client::new(29098, 55003),
        date(2028, 1, 1),
        5,
        Period::month(2028, 2).unwrap(),
        Lock::Open,
        Timestamp::new(date(2028, 3, 1), 9, 30, 0, 0).unwrap(),
    );
    assert!(Batch::new(five).unwrap().check(7, "123456").is_ok());
    assert!(matches!(batch().check(10, "0103").unwrap_err().kind(), ErrorKind::OutsidePeriod { .. }));
    assert!(batch().check(10, "2902").is_ok());
    assert!(matches!(batch().check(1, "0,00").unwrap_err().kind(), ErrorKind::Format { .. }));
    assert!(matches!(batch().check(2, "X").unwrap_err().kind(), ErrorKind::Format { .. }));
}

#[test]
fn empty_and_unknown_fields() {
    let batch = batch();
    for field in [1, 2, 7, 8, 10] {
        assert_eq!(batch.check(field, "").unwrap_err().kind(), &ErrorKind::Required, "{field}");
    }
    assert!(batch.check(14, "").is_ok());
    for field in [0, 126] {
        assert_eq!(batch.check(field, "x").unwrap_err().kind(), &ErrorKind::NoSuchField { count: 125 });
    }
}

#[test]
fn the_field_count_follows_the_formatversion() {
    let text: String = SAMPLE.iter().map(|b| char::from(*b)).collect();
    let version_9: String = text
        .split("\r\n")
        .enumerate()
        .map(|(i, line)| {
            let fields = common::split(line);
            match i {
                0 => {
                    let mut f = fields;
                    f[4] = "9".to_owned();
                    f.join(";")
                }
                _ if fields.len() >= 120 => fields[..120].join(";"),
                _ => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n");
    let bytes: Vec<u8> = version_9.chars().map(|c| u8::try_from(u32::from(c)).unwrap()).collect();
    let batch = Batch::read(&bytes).unwrap();
    assert_eq!(batch.version(), 9);
    assert_eq!(batch.check(121, "x").unwrap_err().kind(), &ErrorKind::NoSuchField { count: 120 });
    assert!(batch.check(120, "").is_ok());
}
