//! The booking batch: build, check, read, write, reconcile.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::booking::{Booking, Side, Turnover};
use crate::check::{self, Mode};
use crate::date::{Date, digits};
use crate::error::{Error, ErrorKind, Result};
use crate::header::{FileKind, Header};
use crate::layout;
use crate::row::{self, Row};
use crate::syntax::{self, Cell, Encoding};

/// DATEV imports at most this many bookings per batch.
const MAX_BOOKINGS: usize = 99_999;

/// A DATEV booking batch (Buchungsstapel): a header and up to 99 999 bookings.
///
/// Build one with [`Batch::new`] and [`Batch::push`], or read one with [`Batch::read`]; write
/// it with [`Batch::to_bytes`]. Everything in a batch has been checked, so writing cannot fail,
/// and a batch read writes back byte for byte.
///
/// ```
/// use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};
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
/// batch.push(
///     Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
///         .with_tax_key("3")
///         .with_document("RE-2028-17")
///         .with_text("Rechnung 17"),
/// )?;
/// let bytes = batch.to_bytes();
/// assert!(bytes.starts_with(b"\"EXTF\";700;21;\"Buchungsstapel\";13;"));
///
/// let read = Batch::read(&bytes)?;
/// assert_eq!(read.bookings()[0].document(), Some("RE-2028-17"));
/// assert_eq!(read.to_bytes(), bytes);
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[doc(alias = "Buchungsstapel")]
pub struct Batch {
    kind: FileKind,
    version: u8,
    encoding: Encoding,
    header: Header,
    /// Line 2 as read; `None`: DATEV's headings of Formatversion 13.
    headings: Option<Box<str>>,
    bookings: Vec<Booking>,
}

impl Batch {
    /// An empty batch with `header`: `EXTF`, Formatversion 13, Windows-1252.
    ///
    /// # Errors
    ///
    /// The first header field DATEV would refuse, on line 1: a Beraternummer outside
    /// 1001–9 999 999, a Sachkontenlänge outside 4–8, a period outside the fiscal year, a
    /// character Windows-1252 lacks, a text too long …
    pub fn new(header: Header) -> Result<Self> {
        header.check(true, Encoding::Windows1252)?;
        Ok(Self {
            kind: FileKind::Extf,
            version: 13,
            encoding: Encoding::Windows1252,
            header,
            headings: None,
            bookings: Vec::new(),
        })
    }

    /// Adds `booking` after checking it against DATEV's rules and this batch's header.
    ///
    /// # Errors
    ///
    /// The first field DATEV would refuse, on the line the booking would have: a Belegdatum
    /// outside the period, an account longer than the Sachkontenlänge allows, a character
    /// Belegfeld 1 does not take, a text too long, a field set that the constructor owns …;
    /// or the 100 000th booking. The batch is unchanged.
    pub fn push(&mut self, booking: Booking) -> Result<()> {
        let line = line_of(self.bookings.len());
        if self.bookings.len() >= MAX_BOOKINGS {
            return Err(Error::at(line, None, ErrorKind::TooManyBookings));
        }
        let count = self.field_count();
        if let Some(field) = booking.refused() {
            let kind = if usize::from(field).wrapping_sub(1) < count {
                ErrorKind::Constructor
            } else {
                ErrorKind::NoSuchField { count }
            };
            return Err(Error::at(line, Some(field), kind));
        }
        let date = check_row(&self.header, count, self.encoding, booking.row(), Mode::Write, line)?;
        if date != booking.date() {
            return Err(self.outside(line));
        }
        self.bookings.push(booking);
        Ok(())
    }

    /// Whether [`push`](Self::push) would take `text` in booking field `field` (1–125) of this
    /// batch: the same rule, without a booking. Pick a fallback per field before pushing.
    ///
    /// ```
    /// # use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};
    /// # let header = Header::new(Client::new(29098, 55003), Date::ymd(2028, 1, 1)?, 4,
    /// #     Period::month(2028, 2)?, Lock::Final, Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?);
    /// let mut batch = Batch::new(header)?;
    /// let reference = "Übergabe 7";
    /// let document = if batch.check(11, reference).is_ok() { reference } else { "UE-7" };
    /// assert_eq!(document, "UE-7"); // Belegfeld 1 takes A–Z a–z 0–9 _ $ & % * + - /
    ///
    /// batch.push(
    ///     Booking::debit(1200, 8400, Amount::cents(100), Date::ymd(2028, 2, 1)?)
    ///         .with_document(document)
    ///         .with_text(reference),
    /// )?;
    /// # Ok::<(), datev::Error>(())
    /// ```
    ///
    /// `text` is DATEV's text, unquoted, as for [`Booking::set`]; empty leaves the field empty.
    /// The batch decides: its encoding (a batch read from UTF-8 takes `ł`, a new one does not),
    /// its Sachkontenlänge (fields 7, 8), its period (field 10, `TTMM`) and its field count.
    /// Rules between two fields — Leistungsdatum with Datum Zuord. Steuerperiode — are checked
    /// by `push`.
    ///
    /// # Errors
    ///
    /// The error `push` would report for this value, naming the field but no line:
    /// `field 11 (Belegfeld 1): 'Ü' at position 1 is not allowed here`. Empty text is
    /// [`ErrorKind::Required`] for fields 1, 2, 7, 8 and 10.
    pub fn check(&self, field: u8, text: &str) -> Result<()> {
        check_cell(&self.header, self.field_count(), self.encoding, field, text, Mode::Write)
            .map_err(|kind| Error::of(field, kind))
    }

    fn outside(&self, line: u32) -> Error {
        let period = self.header.period();
        Error::at(line, Some(10), ErrorKind::OutsidePeriod { from: period.from(), to: period.to() })
    }

    fn field_count(&self) -> usize {
        layout::field_count(self.version).unwrap_or(layout::FIELDS.len())
    }

    /// Reads a booking batch: `EXTF` or `DTVF`, Formatversion 9 to 13, Windows-1252 or UTF-8
    /// with a byte order mark.
    ///
    /// Reading checks what DATEV's check program checks — every field's type and length, the
    /// five mandatory fields, accounts within the Sachkontenlänge, every Belegdatum inside the
    /// period — and keeps everything else as written, so [`to_bytes`](Self::to_bytes) gives
    /// back the same bytes.
    ///
    /// Never panics; time and memory grow linearly with the input.
    ///
    /// # Errors
    ///
    /// The first thing that is not a booking batch DATEV would import, with its line and field.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let (text, encoding) = syntax::decode(bytes)?;
        let mut lines = syntax::lines(&text);
        let (number, line) = lines.next().ok_or_else(|| Error::new(ErrorKind::Empty))??;
        let (raw, found) = syntax::fields(line, number, 31)?;

        let field = |n: usize| raw.get(n - 1).map(|r| r.text());
        let unsupported = |n: u8, expected| Error::at(1, Some(n), ErrorKind::Unsupported { expected });
        let kind = match field(1).as_deref() {
            Some("EXTF") => FileKind::Extf,
            Some("DTVF") => FileKind::Dtvf,
            _ => return Err(unsupported(1, "EXTF or DTVF")),
        };
        if field(2).as_deref() != Some("700") {
            return Err(unsupported(2, "Versionsnummer 700"));
        }
        if field(3).as_deref() != Some("21") {
            return Err(unsupported(3, "Formatkategorie 21 (Buchungsstapel)"));
        }
        if field(4).as_deref() != Some("Buchungsstapel") {
            return Err(unsupported(4, "Buchungsstapel"));
        }
        let version = field(5)
            .and_then(|v| digits::<u8>(v.as_bytes()).filter(|_| !v.is_empty()))
            .filter(|v| layout::field_count(*v).is_some())
            .ok_or_else(|| unsupported(5, "Formatversion 9 to 13"))?;
        if found != 31 {
            return Err(Error::at(1, None, ErrorKind::FieldCount { expected: 31, found }));
        }
        let mut fields = raw.into_iter().enumerate();
        let cells = core::array::from_fn(|_| {
            let (i, raw) = fields.next().unwrap_or_default();
            Cell { field: u8::try_from(i + 1).unwrap_or(0), quoted: raw.quoted, text: raw.text().into() }
        });
        let header = Header::from_cells(cells);
        header.check(false, encoding)?;

        let (_, headings) =
            lines.next().transpose()?.ok_or_else(|| Error::at(2, None, ErrorKind::MissingHeadings))?;
        let mut batch = Self {
            kind,
            version,
            encoding,
            header,
            headings: Some(Box::from(headings)),
            bookings: Vec::new(),
        };
        let count = batch.field_count();
        for line in lines {
            let (number, line) = line?;
            if batch.bookings.len() >= MAX_BOOKINGS {
                return Err(Error::at(number, None, ErrorKind::TooManyBookings));
            }
            let (raw, found) = syntax::fields(line, number, count)?;
            if found != count {
                return Err(Error::at(number, None, ErrorKind::FieldCount { expected: count, found }));
            }
            let mut row = row::Builder::new(line.len(), count);
            for (i, raw) in raw.into_iter().enumerate() {
                row.push(u8::try_from(i + 1).unwrap_or(u8::MAX), raw.quoted, &raw.text());
            }
            let row = row.finish();
            let date = check_row(&batch.header, count, encoding, &row, Mode::Read, number)?;
            batch.bookings.push(Booking::from_row(date, row));
        }
        Ok(batch)
    }

    /// The file: header, column headings and bookings, each line ending CR LF; text quoted with
    /// quotes doubled; Windows-1252, or for a batch read from UTF-8, UTF-8 with its byte order
    /// mark.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let count = self.field_count();
        let mut out = String::with_capacity(512 + self.bookings.len() * (count + 64));
        for (i, cell) in self.header.cells().iter().enumerate() {
            if i > 0 {
                out.push(';');
            }
            syntax::write_field(&mut out, cell.quoted, &cell.text);
        }
        out.push_str("\r\n");
        out.push_str(self.headings.as_deref().unwrap_or(layout::HEADINGS));
        out.push_str("\r\n");
        for booking in &self.bookings {
            let row = booking.row();
            let mut cells = row.iter().peekable();
            for field in 1..=count {
                if field > 1 {
                    out.push(';');
                }
                let field = u8::try_from(field).unwrap_or(u8::MAX);
                match cells.next_if(|c| c.field == field) {
                    Some(cell) => syntax::write_field(&mut out, cell.quoted, cell.text),
                    None => syntax::write_field(&mut out, row.quotes_empty(field), ""),
                }
            }
            out.push_str("\r\n");
        }
        syntax::encode(&out, self.encoding)
    }

    /// The header.
    #[must_use]
    pub fn header(&self) -> &Header {
        &self.header
    }

    /// The bookings, in file order.
    #[must_use]
    pub fn bookings(&self) -> &[Booking] {
        &self.bookings
    }

    /// `EXTF` or `DTVF`.
    #[must_use]
    pub fn kind(&self) -> FileKind {
        self.kind
    }

    /// The Formatversion: 13 for new batches, 9 to 13 for batches read.
    #[must_use]
    pub fn version(&self) -> u8 {
        self.version
    }

    /// The character set: Windows-1252 for new batches; as read otherwise.
    #[must_use]
    pub fn encoding(&self) -> Encoding {
        self.encoding
    }

    /// What DATEV posts per account (Verkehrszahlen), in cents of the batch currency.
    ///
    /// Each booking posts its amount on its side of the account and the other side of the
    /// contra account. A Generalumkehr posts the negative amount on the opposite sides — the
    /// sides of the booking it reverses. A booking in another currency counts with its
    /// Basis-Umsatz.
    ///
    /// ```
    /// use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp, Turnover};
    ///
    /// # let header = Header::new(Client::new(29098, 55003), Date::ymd(2028, 1, 1)?, 4,
    /// #     Period::month(2028, 2)?, Lock::Final, Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?);
    /// let mut batch = Batch::new(header)?;
    /// let day = Date::ymd(2028, 2, 3)?;
    /// batch.push(Booking::debit(1200, 8400, Amount::cents(10_000), day))?;
    /// batch.push(Booking::credit(1200, 8400, Amount::cents(2_500), day).with_reversal())?;
    ///
    /// let turnover = batch.turnover()?;
    /// assert_eq!(turnover[&1200], Turnover { debit: 7_500, credit: 0 });
    /// assert_eq!(turnover[&8400], Turnover { debit: 0, credit: 7_500 });
    /// # Ok::<(), datev::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`ErrorKind::ForeignWithoutBase`] for a booking in another currency without a
    /// Basis-Umsatz in the batch currency.
    pub fn turnover(&self) -> Result<BTreeMap<u32, Turnover>> {
        let currency = self.header.currency();
        let mut out = BTreeMap::<u32, Turnover>::new();
        for (i, booking) in self.bookings.iter().enumerate() {
            let cents = match booking.get(3) {
                None => booking.amount().get(),
                Some(c) if c == currency.as_str() => booking.amount().get(),
                Some(_) => match (booking.get(5), booking.get(6)) {
                    (Some(base), Some(c)) if c == currency.as_str() => check::cents(base).unwrap_or(0),
                    _ => return Err(Error::at(line_of(i), Some(5), ErrorKind::ForeignWithoutBase)),
                },
            };
            let mut amount = i64::try_from(cents).unwrap_or(i64::MAX);
            let mut side = booking.side();
            if booking.is_reversal() {
                amount = -amount;
                side = side.opposite();
            }
            let mut post = |account: u32, side: Side| {
                let entry = out.entry(account).or_default();
                match side {
                    Side::Debit => entry.debit += amount,
                    Side::Credit => entry.credit += amount,
                }
            };
            post(booking.account(), side);
            post(booking.contra(), side.opposite());
        }
        Ok(out)
    }
}

/// The file line of booking `index` (0-based): the header and headings come first.
fn line_of(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX - 3).saturating_add(3)
}

/// Checks one booking line and returns its Belegdatum, resolved inside the period.
fn check_row(
    header: &Header,
    count: usize,
    encoding: Encoding,
    row: &Row,
    mode: Mode,
    line: u32,
) -> Result<Date> {
    let at = |field: u8, kind| Error::at(line, Some(field), kind);
    for cell in row.iter() {
        check_cell(header, count, encoding, cell.field, cell.text, mode)
            .map_err(|kind| at(cell.field, kind))?;
    }
    for field in REQUIRED {
        if row.get(field).is_none() {
            return Err(at(field, ErrorKind::Required));
        }
    }
    if mode == Mode::Write {
        match (row.get(115), row.get(116)) {
            (Some(_), None) => return Err(at(115, ErrorKind::Requires { other: 116 })),
            (None, Some(_)) => return Err(at(116, ErrorKind::Requires { other: 115 })),
            _ => {}
        }
    }
    // Checked above: present, a TTMM inside the period.
    row.get(10)
        .and_then(check::day_month)
        .and_then(|(day, month)| header.period().resolve(day, month))
        .ok_or_else(|| at(10, ErrorKind::Format { expected: "a date TTMM" }))
}

/// The fields every booking line has: Umsatz, Soll/Haben, Konto, Gegenkonto, Belegdatum.
const REQUIRED: [u8; 5] = [1, 2, 7, 8, 10];

/// Every rule about one value of booking field `field`: push, read and [`Batch::check`] share
/// it. Rules between fields stay in [`check_row`].
fn check_cell(
    header: &Header,
    count: usize,
    encoding: Encoding,
    field: u8,
    text: &str,
    mode: Mode,
) -> core::result::Result<(), ErrorKind> {
    if field == 0 || usize::from(field) > count {
        return Err(ErrorKind::NoSuchField { count });
    }
    if text.is_empty() {
        return if REQUIRED.contains(&field) { Err(ErrorKind::Required) } else { Ok(()) };
    }
    match field {
        1 => {
            check::field(field, text, mode)?;
            if check::cents(text) == Some(0) {
                return Err(ErrorKind::Format { expected: "an amount other than 0,00" });
            }
        }
        2 if !matches!(text, "S" | "H") => return Err(ErrorKind::Format { expected: "S or H" }),
        7 | 8 => {
            check::field(field, text, mode)?;
            let max = header.account_length().saturating_add(1);
            if text.len() > usize::from(max) {
                return Err(ErrorKind::AccountLength { max });
            }
        }
        10 => {
            let period = header.period();
            let (day, month) = check::day_month(text).ok_or(ErrorKind::Format { expected: "a date TTMM" })?;
            if period.resolve(day, month).is_none() {
                return Err(ErrorKind::OutsidePeriod { from: period.from(), to: period.to() });
            }
        }
        _ => check::field(field, text, mode)?,
    }
    match syntax::unencodable(text) {
        Some(kind) if mode == Mode::Write && encoding == Encoding::Windows1252 => Err(kind),
        _ => Ok(()),
    }
}
