//! The header line (Kopfsatz) and its values.

use alloc::boxed::Box;
use alloc::string::String;

use crate::booking::Currency;
use crate::date::{Date, Timestamp, digits};
use crate::error::{Error, ErrorKind, Result};
use crate::syntax::{self, Cell, Encoding};

/// Beraternummer and Mandantennummer: whose books the batch goes into.
///
/// Checked by [`Batch::new`](crate::Batch::new): Beraternummer 1001–9 999 999,
/// Mandantennummer 1–99 999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Beraternummer")]
#[doc(alias = "Mandantennummer")]
pub struct Client {
    adviser: u32,
    number: u32,
}

impl Client {
    /// The client `number` (Mandantennummer) of the tax adviser `adviser` (Beraternummer).
    #[must_use]
    pub const fn new(adviser: u32, number: u32) -> Self {
        Self { adviser, number }
    }

    /// The Beraternummer.
    #[must_use]
    pub const fn adviser(self) -> u32 {
        self.adviser
    }

    /// The Mandantennummer.
    #[must_use]
    pub const fn number(self) -> u32 {
        self.number
    }
}

/// `Datum vom` … `Datum bis`: the days the batch's bookings fall on, both included.
///
/// ```
/// use datev::{Date, Period};
///
/// let february = Period::month(2028, 2)?;
/// assert_eq!(february.to(), Date::ymd(2028, 2, 29)?);
/// assert!(february.contains(Date::ymd(2028, 2, 1)?));
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Period {
    from: Date,
    to: Date,
}

impl Period {
    /// `from` … `to`, both included.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::PeriodOrder`] if `from` is after `to`.
    pub const fn new(from: Date, to: Date) -> Result<Self> {
        let (a, b) = ((from.year(), from.month(), from.day()), (to.year(), to.month(), to.day()));
        if a.0 > b.0 || (a.0 == b.0 && (a.1 > b.1 || (a.1 == b.1 && a.2 > b.2))) {
            return Err(Error::new(ErrorKind::PeriodOrder));
        }
        Ok(Self { from, to })
    }

    /// The calendar month `month` of `year`.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::InvalidDate`] for a month outside 1–12 or a year outside 1000–9999.
    pub const fn month(year: u16, month: u8) -> Result<Self> {
        match Date::ymd(year, month, 1) {
            Ok(from) => Ok(Self { from, to: from.month_end() }),
            Err(e) => Err(e),
        }
    }

    /// The single day `date`, for a daily handover.
    #[must_use]
    pub const fn day(date: Date) -> Self {
        Self { from: date, to: date }
    }

    /// `Datum vom`.
    #[must_use]
    pub const fn from(self) -> Date {
        self.from
    }

    /// `Datum bis`.
    #[must_use]
    pub const fn to(self) -> Date {
        self.to
    }

    /// Whether `date` is inside the period.
    #[must_use]
    pub fn contains(self, date: Date) -> bool {
        self.from <= date && date <= self.to
    }

    /// The date inside the period with this day and month: unique, because a period lies
    /// within one fiscal year.
    pub(crate) fn resolve(self, day: u8, month: u8) -> Option<Date> {
        [self.from.year(), self.to.year()]
            .into_iter()
            .filter_map(|year| Date::ymd(year, month, day).ok())
            .find(|date| self.contains(*date))
    }
}

/// Festschreibung: whether DATEV locks the bookings on import.
///
/// There is no default: a locked booking can only be reversed, never edited, so the caller
/// decides, usually with the tax adviser.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[doc(alias = "Festschreibung")]
pub enum Lock {
    /// `1`: the bookings are locked on import, final as German bookkeeping rules expect.
    Final,
    /// `0`: the adviser can still edit them.
    Open,
}

/// The header's Kennzeichen: who made the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[doc(alias = "Kennzeichen")]
pub enum FileKind {
    /// `EXTF`: from a program other than DATEV's. What this crate writes.
    Extf,
    /// `DTVF`: exported by DATEV itself. Read only.
    Dtvf,
}

/// Header fields written as text, quoted (1-based).
const QUOTED: [u8; 12] = [1, 4, 8, 9, 10, 17, 18, 22, 24, 27, 30, 31];

/// The header line: Kennzeichen, format, client, fiscal year, period, Festschreibung and the
/// optional fields of DATEV's 31.
///
/// [`Header::new`] takes the six values DATEV needs and this crate will not guess; the
/// optional ones are chainable setters. Nothing is checked until
/// [`Batch::new`](crate::Batch::new).
///
/// ```
/// use datev::{Client, Date, Header, Lock, Period, Timestamp};
///
/// let header = Header::new(
///     Client::new(29098, 55003),
///     Date::ymd(2028, 1, 1)?,
///     4,
///     Period::month(2028, 2)?,
///     Lock::Final,
///     Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?,
/// )
/// .with_description("Rechnungen 02/2028")
/// .with_exported_by("billing");
/// assert_eq!(header.description(), Some("Rechnungen 02/2028"));
/// assert_eq!(header.get(21), Some("1"));
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(alias = "Kopfsatz")]
pub struct Header {
    cells: [Cell; 31],
}

fn text(field: u8, text: &str) -> Cell {
    Cell { field, quoted: QUOTED.contains(&field), text: Box::from(text) }
}

fn number(field: u8, value: impl core::fmt::Display) -> Cell {
    use core::fmt::Write;
    let mut out = String::new();
    let _ = write!(out, "{value}");
    text(field, &out)
}

fn date(field: u8, date: Date) -> Cell {
    let mut out = String::new();
    date.write_yyyymmdd(&mut out);
    text(field, &out)
}

impl Header {
    /// A header for `client`'s fiscal year starting `fiscal_year_start` (WJ-Beginn), with
    /// account numbers of `account_length` digits (Sachkontenlänge), for the bookings of
    /// `period` (Datum vom … bis), locked or not, created at `created` (Erzeugt am).
    ///
    /// Bezeichnung, Herkunft, Exportiert von, Diktatkürzel and Sachkontenrahmen start empty,
    /// WKZ is `EUR`, Buchungstyp 1 (Finanzbuchführung), Rechnungslegungszweck 0.
    #[must_use]
    pub fn new(
        client: Client,
        fiscal_year_start: Date,
        account_length: u8,
        period: Period,
        lock: Lock,
        created: Timestamp,
    ) -> Self {
        let mut stamp = String::new();
        created.write(&mut stamp);
        let cells = core::array::from_fn(|i| {
            let field = u8::try_from(i + 1).unwrap_or(0);
            match field {
                1 => text(1, "EXTF"),
                2 => text(2, "700"),
                3 => text(3, "21"),
                4 => text(4, "Buchungsstapel"),
                5 => text(5, "13"),
                6 => text(6, &stamp),
                11 => number(11, client.adviser),
                12 => number(12, client.number),
                13 => date(13, fiscal_year_start),
                14 => number(14, account_length),
                15 => date(15, period.from),
                16 => date(16, period.to),
                19 => text(19, "1"),
                20 => text(20, "0"),
                21 => text(21, if lock == Lock::Final { "1" } else { "0" }),
                22 => text(22, "EUR"),
                _ => text(field, ""),
            }
        });
        Self { cells }
    }

    pub(crate) fn from_cells(cells: [Cell; 31]) -> Self {
        Self { cells }
    }

    fn set(mut self, field: u8, value: &str) -> Self {
        self.cells[usize::from(field - 1)].text = Box::from(value);
        self
    }

    /// Bezeichnung (field 17): up to 30 characters, such as `Rechnungen 02/2028`.
    #[must_use]
    pub fn with_description(self, text: &str) -> Self {
        self.set(17, text)
    }

    /// Herkunft (field 8): up to two letters, digits or `_` naming the sending program.
    #[must_use]
    pub fn with_origin(self, code: &str) -> Self {
        self.set(8, code)
    }

    /// Exportiert von (field 9): up to 25 characters, the user or program that exported.
    #[must_use]
    pub fn with_exported_by(self, name: &str) -> Self {
        self.set(9, name)
    }

    /// Diktatkürzel (field 18): two or four capital letters.
    #[must_use]
    pub fn with_dictation(self, code: &str) -> Self {
        self.set(18, code)
    }

    /// Sachkontenrahmen (field 27): the chart of accounts, two or four digits, such as `03`
    /// (SKR 03) or `04`.
    #[must_use]
    pub fn with_chart(self, code: &str) -> Self {
        self.set(27, code)
    }

    /// WKZ (field 22): the batch currency. `EUR` unless set.
    #[must_use]
    pub fn with_currency(self, currency: Currency) -> Self {
        self.set(22, currency.as_str())
    }

    /// Anwendungsinformation (field 31): up to 16 characters for the receiving program.
    #[must_use]
    pub fn with_application_info(self, text: &str) -> Self {
        self.set(31, text)
    }

    /// The text of header field `field` (1–31) without its quotes; `None` when empty or out
    /// of range.
    #[must_use]
    pub fn get(&self, field: u8) -> Option<&str> {
        let cell = self.cells.get(usize::from(field).checked_sub(1)?)?;
        Some(&*cell.text).filter(|t| !t.is_empty())
    }

    fn get_or_empty(&self, field: u8) -> &str {
        self.get(field).unwrap_or("")
    }

    fn number(&self, field: u8) -> u32 {
        digits(self.get_or_empty(field).as_bytes()).unwrap_or(0)
    }

    fn date(&self, field: u8) -> Date {
        Date::parse_yyyymmdd(self.get_or_empty(field)).unwrap_or(Date::MIN)
    }

    /// Beraternummer and Mandantennummer.
    #[must_use]
    pub fn client(&self) -> Client {
        Client::new(self.number(11), self.number(12))
    }

    /// WJ-Beginn: the first day of the fiscal year.
    #[must_use]
    pub fn fiscal_year_start(&self) -> Date {
        self.date(13)
    }

    /// Sachkontenlänge: the digits of a general-ledger account; personal accounts have one
    /// more.
    #[must_use]
    pub fn account_length(&self) -> u8 {
        u8::try_from(self.number(14)).unwrap_or(u8::MAX)
    }

    /// Datum vom … Datum bis.
    #[must_use]
    pub fn period(&self) -> Period {
        Period { from: self.date(15), to: self.date(16) }
    }

    /// Festschreibung.
    #[must_use]
    pub fn lock(&self) -> Lock {
        if self.get(21) == Some("0") { Lock::Open } else { Lock::Final }
    }

    /// Erzeugt am.
    #[must_use]
    pub fn created(&self) -> Timestamp {
        Timestamp::parse(self.get_or_empty(6)).unwrap_or(Timestamp::MIN)
    }

    /// Bezeichnung.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.get(17)
    }

    /// Herkunft.
    #[must_use]
    pub fn origin(&self) -> Option<&str> {
        self.get(8)
    }

    /// Exportiert von.
    #[must_use]
    pub fn exported_by(&self) -> Option<&str> {
        self.get(9)
    }

    /// Diktatkürzel.
    #[must_use]
    pub fn dictation(&self) -> Option<&str> {
        self.get(18)
    }

    /// Sachkontenrahmen.
    #[must_use]
    pub fn chart(&self) -> Option<&str> {
        self.get(27)
    }

    /// WKZ: the batch currency.
    #[must_use]
    pub fn currency(&self) -> Currency {
        Currency::new(self.get_or_empty(22)).unwrap_or(Currency::EUR)
    }

    /// Anwendungsinformation.
    #[must_use]
    pub fn application_info(&self) -> Option<&str> {
        self.get(31)
    }

    pub(crate) fn cells(&self) -> &[Cell; 31] {
        &self.cells
    }

    /// Checks fields 6 to 31 (the caller checks 1 to 5). `strict` adds the rules of DATEV's
    /// format description to the check program's; `encoding` Windows-1252 requires every
    /// character to have a byte.
    pub(crate) fn check(&self, strict: bool, encoding: Encoding) -> Result<()> {
        for cell in &self.cells {
            let field = cell.field;
            let at = |kind| Error::at(1, Some(field), kind);
            if let Some(kind) = syntax::control(&cell.text) {
                return Err(at(kind));
            }
            if encoding == Encoding::Windows1252
                && let Some(kind) = syntax::unencodable(&cell.text)
            {
                return Err(at(kind));
            }
            if field > 5 {
                check_field(field, &cell.text, strict).map_err(at)?;
            }
        }
        let start = self.fiscal_year_start();
        let period = self.period();
        if period.from > period.to {
            return Err(Error::at(1, Some(15), ErrorKind::PeriodOrder));
        }
        let end = start.add_months(12).unwrap_or(Date::MAX);
        for (field, date) in [(15, period.from), (16, period.to)] {
            if date < start || date >= end {
                return Err(Error::at(1, Some(field), ErrorKind::OutsideFiscalYear { start }));
            }
        }
        Ok(())
    }
}

fn max_len(text: &str, max: usize) -> core::result::Result<(), ErrorKind> {
    if text.chars().count() > max { Err(ErrorKind::TooLong { max }) } else { Ok(()) }
}

fn all(text: &str, ok: impl Fn(char) -> bool) -> core::result::Result<(), ErrorKind> {
    match text.chars().enumerate().find(|(_, c)| !ok(*c)) {
        Some((i, ch)) => Err(ErrorKind::Character { ch, position: i + 1 }),
        None => Ok(()),
    }
}

fn one_of(text: &str, values: &[&str], expected: &'static str) -> core::result::Result<(), ErrorKind> {
    if values.contains(&text) { Ok(()) } else { Err(ErrorKind::Format { expected }) }
}

fn in_range(text: &str, min: u32, max: u32, expected: &'static str) -> core::result::Result<(), ErrorKind> {
    match digits::<u32>(text.as_bytes()) {
        Some(n) if !text.is_empty() && (min..=max).contains(&n) => Ok(()),
        _ if text.is_empty() => Err(ErrorKind::Required),
        _ => Err(ErrorKind::Format { expected }),
    }
}

fn this_century(year: u16) -> bool {
    (2000..=2099).contains(&year)
}

fn check_field(field: u8, text: &str, strict: bool) -> core::result::Result<(), ErrorKind> {
    match field {
        6 => match Timestamp::parse(text) {
            Some(t) if this_century(t.date().year()) => Ok(()),
            _ if text.is_empty() => Err(ErrorKind::Required),
            _ => Err(ErrorKind::Format { expected: "a timestamp YYYYMMDDHHMMSSmmm in 2000–2099" }),
        },
        8 => {
            max_len(text, 2)?;
            all(text, |c| c.is_ascii_alphanumeric() || c == '_')
        }
        9 | 10 => max_len(text, 25),
        11 => in_range(text, 1001, 9_999_999, "a Beraternummer 1001–9999999"),
        12 => in_range(text, 1, 99_999, "a Mandantennummer 1–99999"),
        13 | 15 | 16 => match Date::parse_yyyymmdd(text) {
            Some(d) if this_century(d.year()) && (field != 13 || d.day() == 1) => Ok(()),
            _ if text.is_empty() => Err(ErrorKind::Required),
            _ if field == 13 => {
                Err(ErrorKind::Format { expected: "the first day of a month, YYYYMMDD, in 2000–2099" })
            }
            _ => Err(ErrorKind::Format { expected: "a date YYYYMMDD in 2000–2099" }),
        },
        14 => in_range(text, 4, 8, "a Sachkontenlänge 4–8"),
        17 => max_len(text, 30),
        18 if strict => {
            all(text, |c| c.is_ascii_uppercase())?;
            if matches!(text.len(), 0 | 2 | 4) {
                Ok(())
            } else {
                Err(ErrorKind::Format { expected: "two or four capital letters" })
            }
        }
        18 => max_len(text, 4),
        19 if strict => one_of(text, &["1", "2"], "1 or 2"),
        20 if strict => one_of(text, &["0", "30", "40", "50", "64"], "0, 30, 40, 50 or 64"),
        19 | 20 => {
            max_len(text, 2)?;
            all(text, |c| c.is_ascii_digit())
        }
        21 => one_of(text, &["0", "1"], "0 or 1"),
        22 => Currency::new(text)
            .map(|_| ())
            .map_err(|_| ErrorKind::Format { expected: "three capital letters, such as EUR" }),
        27 => {
            all(text, |c| c.is_ascii_digit())?;
            if strict && !matches!(text.len(), 0 | 2 | 4) {
                return Err(ErrorKind::Format { expected: "two or four digits, such as 03" });
            }
            max_len(text, 4)
        }
        28 => {
            all(text, |c| c.is_ascii_digit())?;
            max_len(text, 4)
        }
        31 => max_len(text, 16),
        _ => Ok(()),
    }
}
