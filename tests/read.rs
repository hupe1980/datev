//! Reading: versions, kinds, encodings, and every refusal with its line and field.
#![allow(clippy::cast_possible_truncation)]

mod common;

use common::{batch, booking};
use datev::{Batch, Encoding, ErrorKind, FileKind};

const SAMPLE: &[u8] = include_bytes!("data/EXTF_Buchungsstapel.csv");

/// A batch of two bookings, as text.
fn file() -> String {
    let mut batch = batch();
    batch.push(booking().with_text("Rechnung 17")).unwrap();
    batch.push(booking().with_document("RE-18")).unwrap();
    batch.to_bytes().iter().map(|b| char::from(*b)).collect()
}

/// The bytes of a `file()` text (all characters below U+0100).
fn bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| u8::try_from(u32::from(c)).unwrap()).collect()
}

fn refused(text: &str) -> (Option<u32>, Option<u8>, ErrorKind) {
    let error = Batch::read(&bytes(text)).unwrap_err();
    (error.line(), error.field(), error.kind().clone())
}

/// `file()` with field `field` (1-based) of line `line` replaced by `value`.
fn with_field(line: usize, field: usize, value: &str) -> String {
    let text = file();
    let mut lines: Vec<String> = text.split("\r\n").map(str::to_owned).collect();
    let mut fields = common::split(&lines[line - 1]);
    fields[field - 1] = value.to_owned();
    lines[line - 1] = fields.join(";");
    lines.join("\r\n")
}

#[test]
fn a_batch_written_reads_back() {
    let text = file();
    let batch = Batch::read(&bytes(&text)).unwrap();
    assert_eq!(batch.bookings().len(), 2);
    assert_eq!(batch.bookings()[0].text(), Some("Rechnung 17"));
    assert_eq!(batch.to_bytes(), bytes(&text));
}

#[test]
fn utf8_with_bom_reads_and_writes_back_as_utf8() {
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(SAMPLE);
    let batch = Batch::read(&bytes).unwrap();
    assert_eq!(batch.encoding(), Encoding::Utf8);
    assert_eq!(batch.bookings()[2].text(), Some("Normalabschreibung Gebäude"));
    assert_eq!(batch.to_bytes(), bytes);
}

#[test]
fn without_a_bom_utf8_bytes_are_windows_1252_as_datev_reads_them() {
    let batch = Batch::read(SAMPLE).unwrap();
    assert_eq!(batch.encoding(), Encoding::Windows1252);
    assert_eq!(batch.bookings()[2].text(), Some("Normalabschreibung GebÃ¤ude"));
}

#[test]
fn dtvf_reads_and_writes_back() {
    let text = file().replacen("\"EXTF\"", "\"DTVF\"", 1);
    let batch = Batch::read(&bytes(&text)).unwrap();
    assert_eq!(batch.kind(), FileKind::Dtvf);
    assert_eq!(batch.to_bytes(), bytes(&text));
}

#[test]
fn versions_9_to_13_read_with_their_field_counts() {
    for (version, count) in [(9, 120), (10, 121), (11, 122), (12, 124), (13, 125)] {
        let text = file();
        let mut lines: Vec<String> = text.split("\r\n").map(str::to_owned).collect();
        lines[0] = lines[0].replacen(";13;", &format!(";{version};"), 1);
        for line in &mut lines[1..] {
            if !line.is_empty() {
                let fields = common::split(line);
                *line = fields[..count].join(";");
            }
        }
        let text = lines.join("\r\n");
        let batch = Batch::read(&bytes(&text)).unwrap();
        assert_eq!(batch.version(), version);
        assert_eq!(batch.to_bytes(), bytes(&text), "version {version}");
        // Fields the version lacks cannot be pushed.
        let mut batch = batch;
        if count < 125 {
            let error = batch.push(booking().set(125, "1")).unwrap_err();
            assert_eq!(*error.kind(), ErrorKind::NoSuchField { count });
        }
    }
}

#[test]
fn other_formats_are_refused_by_name() {
    let cases = [
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""XTF";700;21;"Buchungsstapel";13"#, 1),
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""EXTF";510;21;"Buchungsstapel";13"#, 2),
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""EXTF";700;16;"Buchungsstapel";13"#, 3),
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""EXTF";700;21;"Debitoren";13"#, 4),
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""EXTF";700;21;"Buchungsstapel";8"#, 5),
        (r#""EXTF";700;21;"Buchungsstapel";13"#, r#""EXTF";700;21;"Buchungsstapel";14"#, 5),
    ];
    for (from, to, field) in cases {
        let (line, at, kind) = refused(&file().replacen(from, to, 1));
        assert_eq!((line, at), (Some(1), Some(field)), "{to}");
        assert!(matches!(kind, ErrorKind::Unsupported { .. }));
    }
}

#[test]
fn line_endings_must_be_cr_lf() {
    assert_eq!(refused(&file().replace("\r\n", "\n")), (Some(1), None, ErrorKind::LineEnding));
    let text = file();
    assert_eq!(refused(&text[..text.len() - 2]).2, ErrorKind::LineEnding);
    let text = text.replacen("Rechnung 17", "Rechnung\r17", 1);
    assert_eq!(refused(&text).0, Some(3));
}

#[test]
fn quotes_must_balance() {
    assert_eq!(refused(&with_field(3, 14, "\"Rechnung 17")).2, ErrorKind::Quote);
    assert_eq!(refused(&with_field(3, 14, "\"a\"b")).2, ErrorKind::Quote);
    assert_eq!(refused(&with_field(3, 14, "a\"b")), (Some(3), Some(14), ErrorKind::Quote));
}

#[test]
fn control_characters_are_refused() {
    assert_eq!(
        refused(&with_field(3, 14, "\"a\tb\"")),
        (Some(3), Some(14), ErrorKind::ControlCharacter { position: 2 })
    );
}

#[test]
fn field_counts_must_match_the_version() {
    let text = with_field(3, 125, ";");
    assert_eq!(refused(&text), (Some(3), None, ErrorKind::FieldCount { expected: 125, found: 126 }));
    let text = file().replacen(";\"\"\r\n", "\r\n", 1);
    assert_eq!(refused(&text).2, ErrorKind::FieldCount { expected: 31, found: 30 });
}

#[test]
fn the_headings_line_is_required_and_kept_verbatim() {
    let text = file();
    let header = &text[..text.find("\r\n").unwrap() + 2];
    assert_eq!(refused(header), (Some(2), None, ErrorKind::MissingHeadings));
    let custom = format!("{header}Umsatz;Soll/Haben\r\n");
    assert_eq!(Batch::read(&bytes(&custom)).unwrap().to_bytes(), bytes(&custom));
}

#[test]
fn bytes_windows_1252_lacks_are_refused() {
    let mut bytes = bytes(&file());
    let at = bytes.len() - 10;
    bytes[at] = 0x81;
    let error = Batch::read(&bytes).unwrap_err();
    assert_eq!((error.line(), error.kind()), (Some(4), &ErrorKind::UndefinedByte { byte: 0x81 }));
}

#[test]
fn encodings_other_than_windows_1252_and_utf8_are_refused() {
    assert_eq!(refused("").2, ErrorKind::Empty);
    assert_eq!(Batch::read(b"\xFF\xFE\"\0E\0").unwrap_err().kind(), &ErrorKind::Encoding);
    assert_eq!(Batch::read(b"\xFE\xFF\0\"").unwrap_err().kind(), &ErrorKind::Encoding);
    let error = Batch::read(b"\xEF\xBB\xBF\"EXTF\"\r\n\xFF").unwrap_err();
    assert_eq!((error.line(), error.kind()), (Some(2), &ErrorKind::InvalidUtf8));
}

#[test]
fn mandatory_fields_are_required() {
    for field in [1, 2, 7, 8, 10] {
        let (line, at, kind) = refused(&with_field(4, field, ""));
        assert_eq!((line, at, kind), (Some(4), Some(field as u8), ErrorKind::Required));
    }
    assert_eq!(refused(&with_field(3, 2, "\"X\"")).1, Some(2));
    assert_eq!(refused(&with_field(3, 1, "0,00")).1, Some(1));
}

#[test]
fn reading_accepts_what_datevs_check_program_accepts() {
    // An amount without decimals, quoted empty numbers, bare empty texts, a 3-digit Belegdatum,
    // Belegfeld 2 up to 36, Generalumkehr G, Leistungsdatum alone.
    for (field, value) in [
        (1, "64083"),
        (19, "\"\""),
        (3, ""),
        (10, "302"),
        (12, "\"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789\""),
        (118, "\"G\""),
        (115, "03022028"),
    ] {
        let text = with_field(3, field, value);
        let batch = Batch::read(&bytes(&text)).unwrap_or_else(|e| panic!("field {field}: {e}"));
        assert_eq!(batch.to_bytes(), bytes(&text), "field {field}");
    }
    let batch = Batch::read(&bytes(&with_field(3, 118, "\"G\""))).unwrap();
    assert!(batch.bookings()[0].is_reversal());
    let batch = Batch::read(&bytes(&with_field(3, 1, "64083"))).unwrap();
    assert_eq!(batch.bookings()[0].amount().get(), 6_408_300);
}

#[test]
fn values_beyond_the_check_programs_types_are_refused() {
    for (field, value, kind) in [
        (1, "1,234", ErrorKind::Format { expected: "fewer decimals" }),
        (1, "12345678901", ErrorKind::TooLong { max: 10 }),
        (7, "12a", ErrorKind::Character { ch: 'a', position: 3 }),
        (7, "123456", ErrorKind::AccountLength { max: 5 }),
        (
            10,
            "3002",
            ErrorKind::OutsidePeriod { from: common::date(2028, 2, 1), to: common::date(2028, 2, 29) },
        ),
        (
            10,
            "0303",
            ErrorKind::OutsidePeriod { from: common::date(2028, 2, 1), to: common::date(2028, 2, 29) },
        ),
        (14, &format!("\"{}\"", "x".repeat(61)), ErrorKind::TooLong { max: 60 }),
        (115, "31022028", ErrorKind::Format { expected: "a date TTMMJJJJ" }),
    ] {
        assert_eq!(
            refused(&with_field(3, field, value)),
            (Some(3), Some(field as u8), kind),
            "field {field}"
        );
    }
}

#[test]
fn the_header_is_checked_on_read() {
    let (line, field, _) = refused(&with_field(1, 21, "2"));
    assert_eq!((line, field), (Some(1), Some(21)));
    let (_, field, _) = refused(&with_field(1, 11, "999"));
    assert_eq!(field, Some(11));
    let (_, field, kind) = refused(&with_field(1, 16, "20290101"));
    assert_eq!((field, kind), (Some(16), ErrorKind::OutsideFiscalYear { start: common::date(2028, 1, 1) }));
}

#[test]
fn more_than_99999_bookings_are_refused() {
    let text = file();
    let row = &text[text.find("\r\n").unwrap() + 2..];
    let row = &row[row.find("\r\n").unwrap() + 2..];
    let row = &row[..row.find("\r\n").unwrap() + 2];
    let head_end = text.find("\r\n").unwrap() + 2;
    let head_end = head_end + text[head_end..].find("\r\n").unwrap() + 2;
    let mut big = String::with_capacity(head_end + row.len() * 100_000);
    big.push_str(&text[..head_end]);
    for _ in 0..99_999 {
        big.push_str(row);
    }
    assert_eq!(Batch::read(&bytes(&big)).unwrap().bookings().len(), 99_999);
    big.push_str(row);
    assert_eq!(refused(&big), (Some(100_002), None, ErrorKind::TooManyBookings));
}
