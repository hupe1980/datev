//! Every error kind's message, pinned; and no message repeats a field's value.

mod common;

use common::{batch, booking, date, header};
use datev::{Amount, Batch, Booking, Currency, Date, ErrorKind, Period, Timestamp};

#[test]
fn messages_name_line_field_and_datev_name() {
    let error = batch().push(booking().with_document("RE 17")).unwrap_err();
    assert_eq!(error.to_string(), "line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here");
    let error = batch().push(Booking::debit(1200, 8400, Amount::cents(1), date(2028, 3, 31))).unwrap_err();
    assert_eq!(
        error.to_string(),
        "line 3, field 10 (Belegdatum): outside the period 2028-02-01 – 2028-02-29"
    );
    let error = Batch::new(header().with_dictation("W")).unwrap_err();
    assert_eq!(error.field_name(), Some("Diktatkürzel"));
    assert_eq!(error.to_string(), "line 1, field 18 (Diktatkürzel): expected two or four capital letters");
    let error = Batch::read(b"\"EXTF\";510\r\n").unwrap_err();
    assert_eq!(error.to_string(), "line 1, field 2 (Versionsnummer): expected Versionsnummer 700");
    assert_eq!(Date::ymd(2027, 2, 29).unwrap_err().to_string(), "not a calendar date or time");
    assert_eq!(Batch::read(b"").unwrap_err().to_string(), "the input is empty");
}

#[test]
fn every_kind_has_a_message() {
    let cases: &[(ErrorKind, &str)] = &[
        (ErrorKind::InvalidDate, "not a calendar date or time"),
        (ErrorKind::PeriodOrder, "the period starts after it ends"),
        (ErrorKind::Empty, "the input is empty"),
        (
            ErrorKind::Encoding,
            "UTF-16 and UTF-32 are not read; DATEV's default is Windows-1252, UTF-8 needs a byte order mark",
        ),
        (ErrorKind::UndefinedByte { byte: 0x81 }, "byte 0x81 has no character in Windows-1252"),
        (ErrorKind::InvalidUtf8, "not UTF-8, although the file starts with a UTF-8 byte order mark"),
        (ErrorKind::LineEnding, "every line must end with CR LF"),
        (ErrorKind::Quote, "unbalanced quote"),
        (ErrorKind::ControlCharacter { position: 2 }, "control character at position 2"),
        (ErrorKind::FieldCount { expected: 125, found: 124 }, "expected 125 fields, found 124"),
        (ErrorKind::MissingHeadings, "the column headings line is missing"),
        (ErrorKind::Unsupported { expected: "EXTF or DTVF" }, "expected EXTF or DTVF"),
        (ErrorKind::Required, "is required"),
        (ErrorKind::TooLong { max: 60 }, "longer than 60"),
        (ErrorKind::Character { ch: ' ', position: 3 }, "' ' at position 3 is not allowed here"),
        (
            ErrorKind::Unencodable { ch: 'ł', position: 1 },
            "'ł' at position 1 cannot be written in Windows-1252",
        ),
        (ErrorKind::Format { expected: "0 or 1" }, "expected 0 or 1"),
        (
            ErrorKind::OutsidePeriod { from: date(2028, 2, 1), to: date(2028, 2, 29) },
            "outside the period 2028-02-01 – 2028-02-29",
        ),
        (
            ErrorKind::OutsideFiscalYear { start: date(2028, 1, 1) },
            "outside the fiscal year starting 2028-01-01",
        ),
        (ErrorKind::AccountLength { max: 5 }, "more than 5 digits for this Sachkontenlänge"),
        (ErrorKind::TooManyBookings, "more than 99 999 bookings; DATEV imports at most 99 999 per batch"),
        (ErrorKind::Constructor, "is set by Booking::debit or Booking::credit"),
        (ErrorKind::NoSuchField { count: 120 }, "this batch has 120 fields"),
        (ErrorKind::Requires { other: 116 }, "requires field 116 (Datum Zuord. Steuerperiode)"),
        (
            ErrorKind::ForeignWithoutBase,
            "a booking in a foreign currency needs a Basis-Umsatz in the batch currency",
        ),
    ];
    for (kind, message) in cases {
        assert_eq!(kind.to_string(), *message);
    }
}

#[test]
fn messages_never_repeat_a_fields_value() {
    let secret = "Max Mustermann 4711";
    let error = batch().push(booking().with_document(secret)).unwrap_err();
    let message = error.to_string();
    assert_eq!(error.field(), Some(11));
    assert!(message.contains("position 4"), "{message}");
    assert!(!message.contains("Mustermann") && !message.contains("4711"), "{message}");
    assert!(!format!("{error:?}").contains("Mustermann"));

    let error = batch().push(booking().with_text(&format!("{secret}ł"))).unwrap_err();
    assert!(!error.to_string().contains("Mustermann"));
}

#[test]
fn values_that_cannot_exist_are_refused_where_they_are_made() {
    assert!(Timestamp::new(date(2028, 1, 1), 24, 0, 0, 0).is_err());
    assert!(Timestamp::new(date(2028, 1, 1), 0, 0, 0, 1000).is_err());
    assert!(Period::new(date(2028, 2, 2), date(2028, 2, 1)).is_err());
    assert!(Period::month(2028, 13).is_err());
    assert!(Date::ymd(999, 1, 1).is_err());
    assert!(Currency::new("EU").is_err());
    assert!("119.00".parse::<Amount>().is_err());
    assert!("119,0".parse::<Amount>().is_err());
    assert!("-1,00".parse::<Amount>().is_err());
    assert_eq!("0,01".parse::<Amount>().unwrap(), Amount::cents(1));
}
