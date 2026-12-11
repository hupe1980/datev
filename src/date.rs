//! Calendar dates and the header's timestamp.

use core::fmt;

use crate::error::{Error, ErrorKind, Result};

/// A calendar date, years 1000–9999.
///
/// ```
/// use datev::Date;
///
/// let day = Date::ymd(2028, 2, 29)?;
/// assert_eq!(day.to_string(), "2028-02-29");
/// assert!(Date::ymd(2027, 2, 29).is_err());
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

pub(crate) const fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

pub(crate) const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Date {
    pub(crate) const MIN: Self = Self { year: 1000, month: 1, day: 1 };
    pub(crate) const MAX: Self = Self { year: 9999, month: 12, day: 31 };

    /// The date `year`-`month`-`day`.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::InvalidDate`] for a day that does not exist or a year outside 1000–9999.
    pub const fn ymd(year: u16, month: u8, day: u8) -> Result<Self> {
        if year < 1000 || year > 9999 || day == 0 || day > days_in_month(year, month) {
            return Err(Error::new(ErrorKind::InvalidDate));
        }
        Ok(Self { year, month, day })
    }

    /// The year.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// The month, 1–12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, 1–31.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The last day of this date's month.
    pub(crate) const fn month_end(self) -> Self {
        Self { day: days_in_month(self.year, self.month), ..self }
    }

    /// The same day `months` months later, clamped to the month's end; `None` past 9999.
    pub(crate) fn add_months(self, months: u32) -> Option<Self> {
        let index = u32::from(self.year) * 12 + u32::from(self.month - 1) + months;
        let year = u16::try_from(index / 12).ok().filter(|y| *y <= 9999)?;
        let month = u8::try_from(index % 12 + 1).ok()?;
        let day = self.day.min(days_in_month(year, month));
        Some(Self { year, month, day })
    }

    /// `YYYYMMDD`, as in the header.
    pub(crate) fn write_yyyymmdd(self, out: &mut alloc::string::String) {
        use core::fmt::Write;
        let _ = write!(out, "{:04}{:02}{:02}", self.year, self.month, self.day);
    }

    /// `TTMMJJJJ`, as in booking date fields.
    pub(crate) fn write_ttmmjjjj(self, out: &mut alloc::string::String) {
        use core::fmt::Write;
        let _ = write!(out, "{:02}{:02}{:04}", self.day, self.month, self.year);
    }

    /// `TTMM`, the Belegdatum.
    pub(crate) fn write_ttmm(self, out: &mut alloc::string::String) {
        use core::fmt::Write;
        let _ = write!(out, "{:02}{:02}", self.day, self.month);
    }

    /// Parses `YYYYMMDD`.
    pub(crate) fn parse_yyyymmdd(text: &str) -> Option<Self> {
        let b = text.as_bytes();
        if b.len() != 8 || !b.iter().all(u8::is_ascii_digit) {
            return None;
        }
        Self::ymd(digits(&b[0..4])?, digits(&b[4..6])?, digits(&b[6..8])?).ok()
    }

    /// Parses `TTMMJJJJ`.
    pub(crate) fn parse_ttmmjjjj(text: &str) -> Option<Self> {
        let b = text.as_bytes();
        if b.len() != 8 || !b.iter().all(u8::is_ascii_digit) {
            return None;
        }
        Self::ymd(digits(&b[4..8])?, digits(&b[2..4])?, digits(&b[0..2])?).ok()
    }
}

/// The decimal value of ASCII digits, if it fits.
pub(crate) fn digits<T: TryFrom<u64>>(bytes: &[u8]) -> Option<T> {
    let mut value: u64 = 0;
    for b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u64::from(b - b'0'))?;
    }
    T::try_from(value).ok()
}

impl fmt::Display for Date {
    /// ISO 8601: `2028-02-29`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// When the file was created: the header's `Erzeugt am`, to the millisecond.
///
/// The crate has no clock; the caller says when.
///
/// ```
/// use datev::{Date, Timestamp};
///
/// let created = Timestamp::new(Date::ymd(2024, 1, 30)?, 14, 4, 40, 439)?;
/// assert_eq!(created.to_string(), "2024-01-30 14:04:40.439");
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Erzeugt am")]
pub struct Timestamp {
    date: Date,
    hour: u8,
    minute: u8,
    second: u8,
    millis: u16,
}

impl Timestamp {
    pub(crate) const MIN: Self = Self { date: Date::MIN, hour: 0, minute: 0, second: 0, millis: 0 };

    /// `date` at `hour`:`minute`:`second`.`millis`.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::InvalidDate`] for an hour above 23, a minute or second above 59, or
    /// milliseconds above 999.
    pub const fn new(date: Date, hour: u8, minute: u8, second: u8, millis: u16) -> Result<Self> {
        if hour > 23 || minute > 59 || second > 59 || millis > 999 {
            return Err(Error::new(ErrorKind::InvalidDate));
        }
        Ok(Self { date, hour, minute, second, millis })
    }

    /// The date.
    #[must_use]
    pub const fn date(self) -> Date {
        self.date
    }

    /// The hour, 0–23.
    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// The minute, 0–59.
    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// The second, 0–59.
    #[must_use]
    pub const fn second(self) -> u8 {
        self.second
    }

    /// The millisecond, 0–999.
    #[must_use]
    pub const fn millis(self) -> u16 {
        self.millis
    }

    /// `YYYYMMDDHHMMSSmmm`.
    pub(crate) fn write(self, out: &mut alloc::string::String) {
        use core::fmt::Write;
        self.date.write_yyyymmdd(out);
        let _ = write!(out, "{:02}{:02}{:02}{:03}", self.hour, self.minute, self.second, self.millis);
    }

    /// Parses `YYYYMMDDHHMMSSmmm`.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let b = text.as_bytes();
        if b.len() != 17 {
            return None;
        }
        let date = Date::parse_yyyymmdd(text.get(0..8)?)?;
        Self::new(date, digits(&b[8..10])?, digits(&b[10..12])?, digits(&b[12..14])?, digits(&b[14..17])?)
            .ok()
    }
}

impl fmt::Display for Timestamp {
    /// `2024-01-30 14:04:40.439`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:02}:{:02}:{:02}.{:03}", self.date, self.hour, self.minute, self.second, self.millis)
    }
}
