//! Writing: what DATEV's format description requires, and every defect other writers have.
#![allow(clippy::naive_bytecount)]

mod common;

use common::{batch, booking, date, fields, header};
use datev::{Amount, Batch, Booking, Client, Currency, ErrorKind, Header, Lock, Period, Timestamp};

#[test]
fn header_line_is_datevs() {
    let bytes = batch().to_bytes();
    let text = String::from_utf8(bytes[..200].to_vec()).unwrap_or_default();
    assert!(text.starts_with(
        "\"EXTF\";700;21;\"Buchungsstapel\";13;20280301093000000;;\"\";\"\";\"\";29098;55003;20280101;4;20280201;20280229;\"\";\"\";1;0;1;\"EUR\";;\"\";;;\"\";;;\"\";\"\"\r\n"
    ));
}

#[test]
fn a_new_batch_has_datevs_headings_and_125_fields() {
    let mut batch = batch();
    batch.push(booking()).unwrap();
    let bytes = batch.to_bytes();
    assert_eq!(fields(&bytes, 2).len(), 125);
    assert_eq!(fields(&bytes, 3).len(), 125);
    assert_eq!(fields(&bytes, 2)[9], "Belegdatum");
}

#[test]
fn every_line_ends_with_cr_lf_the_last_included() {
    let mut batch = batch();
    batch.push(booking()).unwrap();
    let bytes = batch.to_bytes();
    assert!(bytes.ends_with(b"\r\n"));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 3);
    assert_eq!(bytes.windows(2).filter(|w| w == b"\r\n").count(), 3);
}

#[test]
fn amounts_are_cents_with_a_decimal_comma_never_a_float() {
    let mut batch = batch();
    for cents in [1, 10, 11_900, 999_999_999_999] {
        batch.push(Booking::debit(1200, 8400, Amount::cents(cents), date(2028, 2, 3))).unwrap();
    }
    let bytes = batch.to_bytes();
    let amounts: Vec<String> = (3..7).map(|line| fields(&bytes, line)[0].clone()).collect();
    assert_eq!(amounts, ["0,01", "0,10", "119,00", "9999999999,99"]);
}

#[test]
fn an_amount_beyond_ten_digits_is_refused() {
    let error = batch().push(Booking::debit(1200, 8400, Amount::cents(1_000_000_000_000), date(2028, 2, 3)));
    let error = error.unwrap_err();
    assert_eq!((error.line(), error.field()), (Some(3), Some(1)));
    assert_eq!(*error.kind(), ErrorKind::TooLong { max: 10 });
}

#[test]
fn a_zero_amount_is_refused() {
    let error = batch().push(Booking::debit(1200, 8400, Amount::cents(0), date(2028, 2, 3))).unwrap_err();
    assert_eq!(error.field(), Some(1));
}

#[test]
fn empty_text_fields_are_quoted_and_empty_numbers_bare() {
    let mut batch = batch();
    batch.push(booking()).unwrap();
    let row = fields(&batch.to_bytes(), 3);
    assert_eq!(
        &row[..14],
        [
            "119,00", "\"S\"", "\"\"", "", "", "\"\"", "10001", "8400", "\"\"", "0302", "\"\"", "\"\"", "",
            "\"\""
        ]
    );
}

#[test]
fn quotes_in_text_are_doubled_and_the_row_keeps_125_fields() {
    let text = "a\";\"1;\"S";
    let link = "BEDI \"E0A0B1C2-0000-0000-0000-000000000000\"";
    let mut batch = batch();
    batch.push(booking().with_text(text).with_link(link)).unwrap();
    let bytes = batch.to_bytes();
    assert_eq!(fields(&bytes, 3).len(), 125);
    assert_eq!(fields(&bytes, 3)[13], "\"a\"\";\"\"1;\"\"S\"");
    let read = Batch::read(&bytes).unwrap();
    assert_eq!(read.bookings()[0].text(), Some(text));
    assert_eq!(read.bookings()[0].link(), Some(link));
}

#[test]
fn a_line_break_in_a_text_is_refused() {
    let error = batch().push(booking().with_text("Rechnung\r\n17")).unwrap_err();
    assert_eq!(error.field(), Some(14));
    assert_eq!(*error.kind(), ErrorKind::ControlCharacter { position: 9 });
}

#[test]
fn text_is_windows_1252_not_latin_1() {
    let mut batch = batch();
    batch.push(booking().with_text("€ „Müller“ – 5 %")).unwrap();
    let bytes = batch.to_bytes();
    let expected: &[u8] = b"\"\x80 \x84M\xFCller\x93 \x96 5 %\"";
    assert!(bytes.windows(expected.len()).any(|w| w == expected));
}

#[test]
fn a_character_windows_1252_lacks_is_refused_not_replaced() {
    let error = batch().push(booking().with_text("Łódź")).unwrap_err();
    assert_eq!(error.field(), Some(14));
    assert_eq!(*error.kind(), ErrorKind::Unencodable { ch: 'Ł', position: 1 });
}

#[test]
fn a_text_too_long_is_refused_not_truncated() {
    let error = batch().push(booking().with_text(&"x".repeat(61))).unwrap_err();
    assert_eq!(error.field(), Some(14));
    assert_eq!(*error.kind(), ErrorKind::TooLong { max: 60 });
    batch().push(booking().with_text(&"ä".repeat(60))).unwrap();
}

#[test]
fn belegfeld_1_takes_only_datevs_characters() {
    let error = batch().push(booking().with_document("RE 17")).unwrap_err();
    assert_eq!(error.field(), Some(11));
    assert_eq!(*error.kind(), ErrorKind::Character { ch: ' ', position: 3 });
    batch().push(booking().with_document("Az_$&%*+-/09")).unwrap();
    let error = batch().push(booking().with_document(&"1".repeat(37))).unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::TooLong { max: 36 });
}

#[test]
fn belegdatum_outside_the_period_is_refused() {
    let error = batch().push(Booking::debit(1200, 8400, Amount::cents(1), date(2028, 3, 1))).unwrap_err();
    assert_eq!((error.line(), error.field()), (Some(3), Some(10)));
    assert!(matches!(error.kind(), ErrorKind::OutsidePeriod { .. }));
}

#[test]
fn belegdatum_is_ttmm_and_its_year_comes_from_the_period() {
    // Fiscal year April to March: a booking on 1 January belongs to the next calendar year.
    let header = Header::new(
        Client::new(29098, 55003),
        date(2027, 4, 1),
        4,
        Period::month(2028, 1).unwrap(),
        Lock::Final,
        Timestamp::new(date(2028, 2, 1), 0, 0, 0, 0).unwrap(),
    );
    let mut batch = Batch::new(header).unwrap();
    batch.push(Booking::credit(1200, 8400, Amount::cents(1), date(2028, 1, 1))).unwrap();
    let bytes = batch.to_bytes();
    assert_eq!(fields(&bytes, 3)[9], "0101");
    assert_eq!(Batch::read(&bytes).unwrap().bookings()[0].date(), date(2028, 1, 1));
}

#[test]
fn accounts_are_checked_against_the_sachkontenlaenge() {
    batch().push(Booking::debit(99999, 8400, Amount::cents(1), date(2028, 2, 3))).unwrap();
    let error = batch().push(Booking::debit(100_000, 8400, Amount::cents(1), date(2028, 2, 3))).unwrap_err();
    assert_eq!(error.field(), Some(7));
    assert_eq!(*error.kind(), ErrorKind::AccountLength { max: 5 });
    let error = batch().push(Booking::debit(1200, 0, Amount::cents(1), date(2028, 2, 3))).unwrap_err();
    assert_eq!(error.field(), Some(8));
}

#[test]
fn festschreibung_is_the_callers_choice() {
    let open = Header::new(
        Client::new(29098, 55003),
        date(2028, 1, 1),
        4,
        Period::month(2028, 2).unwrap(),
        Lock::Open,
        Timestamp::new(date(2028, 3, 1), 9, 30, 0, 0).unwrap(),
    );
    let bytes = Batch::new(open).unwrap().to_bytes();
    assert_eq!(fields(&bytes, 1)[20], "0");
    assert_eq!(fields(&batch().to_bytes(), 1)[20], "1");
}

#[test]
fn constructor_fields_cannot_be_set() {
    for field in [1, 2, 7, 8, 10] {
        let error = batch().push(booking().set(field, "1")).unwrap_err();
        assert_eq!((error.field(), error.kind()), (Some(field), &ErrorKind::Constructor));
    }
    let error = batch().push(booking().set(126, "1")).unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::NoSuchField { count: 125 });
}

#[test]
fn any_field_can_be_set_by_number_and_is_checked() {
    let mut batch = batch();
    batch.push(booking().set(39, "12,5").set(104, "03022028")).unwrap();
    let error = batch.push(booking().set(39, "12.5")).unwrap_err();
    assert_eq!((error.line(), error.field()), (Some(4), Some(39)));
    assert_eq!(*error.kind(), ErrorKind::Character { ch: '.', position: 3 });
    let error = batch.push(booking().set(104, "30022028")).unwrap_err();
    assert_eq!(error.field(), Some(104));
}

#[test]
fn foreign_currency_keeps_kurs_with_six_decimals() {
    let mut batch = batch();
    let gbp = Currency::new("GBP").unwrap();
    batch.push(booking().with_currency(gbp).set(4, "0,830000").set(5, "143,37").set(6, "EUR")).unwrap();
    let row = fields(&batch.to_bytes(), 3);
    assert_eq!(&row[2..6], ["\"GBP\"", "0,830000", "143,37", "\"EUR\""]);
    let error = Batch::new(header()).unwrap().push(booking().set(4, "0,8")).unwrap_err();
    assert_eq!(error.field(), Some(4));
}

#[test]
fn service_date_needs_its_tax_period() {
    let mut batch = batch();
    batch.push(booking().with_service_date(date(2028, 1, 31), date(2028, 2, 3))).unwrap();
    let row = fields(&batch.to_bytes(), 3);
    assert_eq!(&row[114..116], ["31012028", "03022028"]);
    let error = Batch::new(header()).unwrap().push(booking().set(115, "31012028")).unwrap_err();
    assert_eq!((error.field(), error.kind()), (Some(115), &ErrorKind::Requires { other: 116 }));
}

#[test]
fn generalumkehr_is_written_as_1() {
    let mut batch = batch();
    batch.push(booking().with_reversal()).unwrap();
    assert_eq!(fields(&batch.to_bytes(), 3)[117], "\"1\"");
    let error = Batch::new(header()).unwrap().push(booking().set(118, "G")).unwrap_err();
    assert_eq!(error.field(), Some(118));
}

#[test]
fn bu_schluessel_is_one_to_four_digits_as_given() {
    let mut batch = batch();
    for key in ["3", "40", "501", "6501"] {
        batch.push(booking().with_tax_key(key)).unwrap();
    }
    assert_eq!(fields(&batch.to_bytes(), 4)[8], "\"40\"");
    let error = Batch::new(header()).unwrap().push(booking().with_tax_key("4a")).unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::Character { ch: 'a', position: 2 });
}

#[test]
fn a_refused_booking_leaves_the_batch_unchanged() {
    let mut batch = batch();
    batch.push(booking()).unwrap();
    let before = batch.clone();
    assert!(batch.push(booking().with_text("Ł")).is_err());
    assert_eq!(batch, before);
}

#[test]
fn the_100000th_booking_is_refused() {
    let mut batch = batch();
    for _ in 0..99_999 {
        batch.push(booking()).unwrap();
    }
    let error = batch.push(booking()).unwrap_err();
    assert_eq!((error.line(), error.kind()), (Some(100_002), &ErrorKind::TooManyBookings));
}

fn refused_header(header: Header) -> (Option<u8>, ErrorKind) {
    let error = Batch::new(header).unwrap_err();
    assert_eq!(error.line(), Some(1));
    (error.field(), error.kind().clone())
}

#[test]
fn header_values_are_checked() {
    let at = |adviser, client, start, length, period| {
        Header::new(
            Client::new(adviser, client),
            start,
            length,
            period,
            Lock::Final,
            Timestamp::new(date(2028, 3, 1), 9, 30, 0, 0).unwrap(),
        )
    };
    let feb = Period::month(2028, 2).unwrap();
    let jan1 = date(2028, 1, 1);
    assert_eq!(refused_header(at(1000, 1, jan1, 4, feb)).0, Some(11));
    assert_eq!(refused_header(at(10_000_000, 1, jan1, 4, feb)).0, Some(11));
    assert_eq!(refused_header(at(1001, 0, jan1, 4, feb)).0, Some(12));
    assert_eq!(refused_header(at(1001, 100_000, jan1, 4, feb)).0, Some(12));
    assert_eq!(refused_header(at(1001, 1, date(2028, 1, 2), 4, feb)).0, Some(13));
    assert_eq!(refused_header(at(1001, 1, jan1, 3, feb)).0, Some(14));
    assert_eq!(refused_header(at(1001, 1, jan1, 9, feb)).0, Some(14));
    let across = Period::new(date(2027, 12, 1), date(2028, 1, 31)).unwrap();
    assert_eq!(
        refused_header(at(1001, 1, jan1, 4, across)),
        (Some(15), ErrorKind::OutsideFiscalYear { start: jan1 })
    );
    let next = Period::month(2029, 1).unwrap();
    assert_eq!(refused_header(at(1001, 1, jan1, 4, next)).0, Some(15));
    assert!(Batch::new(at(1001, 1, jan1, 8, Period::new(jan1, date(2028, 12, 31)).unwrap())).is_ok());
}

#[test]
fn header_texts_are_checked() {
    assert_eq!(refused_header(header().with_description(&"x".repeat(31))).0, Some(17));
    assert_eq!(refused_header(header().with_description("Łódź")).0, Some(17));
    assert_eq!(refused_header(header().with_origin("R E")).0, Some(8));
    assert_eq!(refused_header(header().with_exported_by(&"x".repeat(26))).0, Some(9));
    assert_eq!(refused_header(header().with_dictation("W")).0, Some(18));
    assert_eq!(refused_header(header().with_chart("3")).0, Some(27));
    assert_eq!(refused_header(header().with_application_info(&"x".repeat(17))).0, Some(31));
    let ok = header()
        .with_description("Rechnungen 02/2028")
        .with_origin("RE")
        .with_exported_by("Max Mustermann")
        .with_dictation("WD")
        .with_chart("03")
        .with_currency(Currency::new("CHF").unwrap())
        .with_application_info("billing 1.0");
    let batch = Batch::new(ok).unwrap();
    let read = Batch::read(&batch.to_bytes()).unwrap();
    assert_eq!(read.header(), batch.header());
    assert_eq!(read.header().exported_by(), Some("Max Mustermann"));
    assert_eq!(read.header().currency().as_str(), "CHF");
}

#[test]
fn erzeugt_am_must_be_this_century() {
    let header = Header::new(
        Client::new(29098, 55003),
        date(2028, 1, 1),
        4,
        Period::month(2028, 2).unwrap(),
        Lock::Final,
        Timestamp::new(date(1999, 12, 31), 23, 59, 59, 999).unwrap(),
    );
    assert_eq!(refused_header(header).0, Some(6));
}

#[test]
fn a_day_period_makes_a_daily_handover() {
    let day = date(2028, 2, 29);
    let header = Header::new(
        Client::new(29098, 55003),
        date(2028, 1, 1),
        4,
        Period::day(day),
        Lock::Final,
        Timestamp::new(day, 23, 0, 0, 0).unwrap(),
    );
    let mut batch = Batch::new(header).unwrap();
    batch.push(Booking::debit(1200, 8400, Amount::cents(1), day)).unwrap();
    assert!(batch.push(Booking::debit(1200, 8400, Amount::cents(1), date(2028, 2, 28))).is_err());
}
