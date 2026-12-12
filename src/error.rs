//! The one error type.

use core::fmt;

use crate::date::Date;
use crate::layout;

/// Why a batch, a booking or a file was refused.
///
/// An error names the line of the file it concerns (1 is the header, 2 the column headings,
/// 3 the first booking; for a booking being pushed, the line it would have; none for
/// [`Batch::check`](crate::Batch::check)), the field by DATEV's number and name, and what was
/// expected. It never repeats a field's content beyond
/// the one character at fault, so it can be logged without leaking booking texts.
///
/// ```
/// use datev::{Amount, Batch, Booking, Client, Date, ErrorKind, Header, Lock, Period, Timestamp};
///
/// let header = Header::new(
///     Client::new(29098, 55003),
///     Date::ymd(2028, 1, 1)?,
///     4,
///     Period::month(2028, 2)?,
///     Lock::Final,
///     Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?,
/// );
/// let mut batch = Batch::new(header)?;
/// let booking = Booking::debit(1200, 8400, Amount::cents(100), Date::ymd(2028, 2, 1)?)
///     .with_document("RE 17");
/// let error = batch.push(booking).unwrap_err();
/// assert_eq!(error.line(), Some(3));
/// assert_eq!(error.field(), Some(11));
/// assert_eq!(error.field_name(), Some("Belegfeld 1"));
/// assert!(matches!(error.kind(), ErrorKind::Character { ch: ' ', position: 3 }));
/// assert_eq!(
///     error.to_string(),
///     "line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here",
/// );
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    line: Option<u32>,
    field: Option<u8>,
    kind: ErrorKind,
}

/// What was wrong. Match on it; the list grows (`#[non_exhaustive]`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// Not a calendar date or time of day, or a year outside 1000–9999.
    InvalidDate,
    /// A period whose start is after its end.
    PeriodOrder,
    /// The input is empty.
    Empty,
    /// A UTF-16 or UTF-32 byte order mark. DATEV's default is Windows-1252; UTF-8 needs its BOM.
    Encoding,
    /// A byte Windows-1252 leaves unassigned (`0x81 0x8D 0x8F 0x90 0x9D`).
    UndefinedByte {
        /// The byte.
        byte: u8,
    },
    /// Bytes after a UTF-8 byte order mark that are not UTF-8.
    InvalidUtf8,
    /// A line that does not end with CR LF, or a CR or LF on its own.
    LineEnding,
    /// An unterminated quote, or a quote inside an unquoted field.
    Quote,
    /// A control character inside a field (DATEV forbids line breaks and control characters).
    ControlCharacter {
        /// 1-based character position in the field.
        position: usize,
    },
    /// A line with the wrong number of fields for the batch's Formatversion.
    FieldCount {
        /// What the Formatversion requires.
        expected: usize,
        /// What the line has.
        found: usize,
    },
    /// The file ends before the column headings line.
    MissingHeadings,
    /// A header value this crate does not read: another Kennzeichen, Versionsnummer,
    /// Formatkategorie or Formatversion.
    Unsupported {
        /// What the crate reads.
        expected: &'static str,
    },
    /// A mandatory field is empty.
    Required,
    /// More characters (text) or integer digits (numbers) than the field holds.
    TooLong {
        /// The limit.
        max: usize,
    },
    /// A character the field does not allow.
    Character {
        /// The character.
        ch: char,
        /// 1-based character position in the field.
        position: usize,
    },
    /// A character the batch's encoding (Windows-1252) cannot represent. Never replaced.
    Unencodable {
        /// The character.
        ch: char,
        /// 1-based character position in the field.
        position: usize,
    },
    /// A value not in the field's form.
    Format {
        /// The form DATEV requires.
        expected: &'static str,
    },
    /// A Belegdatum outside the header's Datum vom … Datum bis.
    OutsidePeriod {
        /// Datum vom.
        from: Date,
        /// Datum bis.
        to: Date,
    },
    /// Datum vom … Datum bis not inside the fiscal year that starts at WJ-Beginn.
    OutsideFiscalYear {
        /// WJ-Beginn.
        start: Date,
    },
    /// An account number longer than the Sachkontenlänge allows (Personenkonten: one digit
    /// more).
    AccountLength {
        /// The most digits allowed.
        max: u8,
    },
    /// The 100 000th booking: DATEV imports at most 99 999 per batch.
    TooManyBookings,
    /// [`Booking::set`](crate::Booking::set) on a field the constructor owns (1, 2, 7, 8, 10).
    Constructor,
    /// A field number the batch's Formatversion lacks.
    NoSuchField {
        /// The number of fields of the batch.
        count: usize,
    },
    /// A field that DATEV accepts only together with another.
    Requires {
        /// The other field's number.
        other: u8,
    },
    /// [`Batch::turnover`](crate::Batch::turnover): a booking in a foreign currency without a
    /// Basis-Umsatz in the batch currency.
    ForeignWithoutBase,
}

impl Error {
    pub(crate) const fn new(kind: ErrorKind) -> Self {
        Self { line: None, field: None, kind }
    }

    /// An error about one value, outside any line.
    pub(crate) const fn of(field: u8, kind: ErrorKind) -> Self {
        Self { line: None, field: Some(field), kind }
    }

    pub(crate) const fn at(line: u32, field: Option<u8>, kind: ErrorKind) -> Self {
        Self { line: Some(line), field, kind }
    }

    /// What was wrong.
    #[must_use]
    pub const fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    /// The line of the file: 1 the header, 2 the column headings, 3 the first booking.
    #[must_use]
    pub const fn line(&self) -> Option<u32> {
        self.line
    }

    /// DATEV's field number, in the header (line 1) or in a booking line.
    #[must_use]
    pub const fn field(&self) -> Option<u8> {
        self.field
    }

    /// DATEV's name of [`field`](Self::field), such as `Belegfeld 1` or `Festschreibung`.
    #[must_use]
    pub fn field_name(&self) -> Option<&'static str> {
        let field = self.field?;
        if self.line == Some(1) { layout::header_name(field) } else { layout::field_name(field) }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sep = "";
        if let Some(line) = self.line {
            write!(f, "line {line}")?;
            sep = ", ";
        }
        if let Some(field) = self.field {
            write!(f, "{sep}field {field}")?;
            if let Some(name) = self.field_name() {
                write!(f, " ({name})")?;
            }
            sep = ", ";
        }
        if !sep.is_empty() {
            f.write_str(": ")?;
        }
        fmt::Display::fmt(&self.kind, f)
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate => f.write_str("not a calendar date or time"),
            Self::PeriodOrder => f.write_str("the period starts after it ends"),
            Self::Empty => f.write_str("the input is empty"),
            Self::Encoding => f.write_str(
                "UTF-16 and UTF-32 are not read; DATEV's default is Windows-1252, UTF-8 needs a byte order mark",
            ),
            Self::UndefinedByte { byte } => {
                write!(f, "byte 0x{byte:02X} has no character in Windows-1252")
            }
            Self::InvalidUtf8 => f.write_str("not UTF-8, although the file starts with a UTF-8 byte order mark"),
            Self::LineEnding => f.write_str("every line must end with CR LF"),
            Self::Quote => f.write_str("unbalanced quote"),
            Self::ControlCharacter { position } => {
                write!(f, "control character at position {position}")
            }
            Self::FieldCount { expected, found } => {
                write!(f, "expected {expected} fields, found {found}")
            }
            Self::MissingHeadings => f.write_str("the column headings line is missing"),
            Self::Required => f.write_str("is required"),
            Self::TooLong { max } => write!(f, "longer than {max}"),
            Self::Character { ch, position } => {
                write!(f, "{ch:?} at position {position} is not allowed here")
            }
            Self::Unencodable { ch, position } => {
                write!(f, "{ch:?} at position {position} cannot be written in Windows-1252")
            }
            Self::Unsupported { expected } | Self::Format { expected } => write!(f, "expected {expected}"),
            Self::OutsidePeriod { from, to } => write!(f, "outside the period {from} – {to}"),
            Self::OutsideFiscalYear { start } => {
                write!(f, "outside the fiscal year starting {start}")
            }
            Self::AccountLength { max } => {
                write!(f, "more than {max} digits for this Sachkontenlänge")
            }
            Self::TooManyBookings => {
                f.write_str("more than 99 999 bookings; DATEV imports at most 99 999 per batch")
            }
            Self::Constructor => f.write_str("is set by Booking::debit or Booking::credit"),
            Self::NoSuchField { count } => write!(f, "this batch has {count} fields"),
            Self::Requires { other } => match layout::field_name(*other) {
                Some(name) => write!(f, "requires field {other} ({name})"),
                None => write!(f, "requires field {other}"),
            },
            Self::ForeignWithoutBase => f.write_str(
                "a booking in a foreign currency needs a Basis-Umsatz in the batch currency",
            ),
        }
    }
}

impl core::error::Error for Error {}

/// `Result` with this crate's [`Error`].
pub type Result<T> = core::result::Result<T, Error>;
