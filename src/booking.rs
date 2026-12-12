//! One booking line (Buchungssatz) and its values.

use alloc::string::String;
use core::fmt;
use core::str::FromStr;

use crate::check;
use crate::date::{Date, digits};
use crate::error::{Error, ErrorKind, Result};
use crate::layout::FIELDS;
use crate::row::{Builder, Row};

/// An amount in whole cents, never negative: the side says which way it goes.
///
/// DATEV writes it with a decimal comma and two decimals.
///
/// ```
/// use datev::Amount;
///
/// let amount: Amount = "119,00".parse()?;
/// assert_eq!(amount, Amount::cents(11_900));
/// assert_eq!(amount.to_string(), "119,00");
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Umsatz")]
pub struct Amount(u64);

impl Amount {
    /// `cents` cents.
    #[must_use]
    pub const fn cents(cents: u64) -> Self {
        Self(cents)
    }

    /// The amount in cents.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Amount {
    /// `119,00`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02}", self.0 / 100, self.0 % 100)
    }
}

impl FromStr for Amount {
    type Err = Error;

    /// DATEV's form: digits, a decimal comma and two decimals, such as `119,00`.
    fn from_str(text: &str) -> Result<Self> {
        let well_formed = matches!(text.split_once(','), Some((w, d))
            if !w.is_empty() && d.len() == 2 && w.bytes().chain(d.bytes()).all(|b| b.is_ascii_digit()));
        match check::cents(text) {
            Some(cents) if well_formed => Ok(Self(cents)),
            _ => Err(Error::new(ErrorKind::Format { expected: "an amount such as 119,00" })),
        }
    }
}

/// Soll/Haben-Kennzeichen: which side of [`Booking::account`] the amount goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[doc(alias = "Soll/Haben-Kennzeichen")]
pub enum Side {
    /// `S`, Soll: the account is debited, the contra account credited.
    Debit,
    /// `H`, Haben: the account is credited, the contra account debited.
    Credit,
}

impl Side {
    /// The other side.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Debit => Self::Credit,
            Self::Credit => Self::Debit,
        }
    }

    const fn code(self) -> &'static str {
        match self {
            Self::Debit => "S",
            Self::Credit => "H",
        }
    }
}

impl fmt::Display for Side {
    /// DATEV's letter: `S` or `H`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A currency code (WKZ): three capital letters, such as `EUR`.
///
/// ```
/// use datev::Currency;
///
/// assert_eq!(Currency::new("GBP")?.as_str(), "GBP");
/// assert!(Currency::new("eur").is_err());
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "WKZ")]
pub struct Currency([u8; 3]);

impl Currency {
    /// Euro.
    pub const EUR: Self = Self(*b"EUR");

    /// The currency `code`.
    ///
    /// # Errors
    ///
    /// [`ErrorKind::Format`] unless `code` is three ASCII capital letters.
    pub fn new(code: &str) -> Result<Self> {
        match code.as_bytes() {
            &[a, b, c] if [a, b, c].iter().all(u8::is_ascii_uppercase) => Ok(Self([a, b, c])),
            _ => Err(Error::new(ErrorKind::Format { expected: "three capital letters, such as EUR" })),
        }
    }

    /// The code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl fmt::Debug for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Currency({})", self.as_str())
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What DATEV posts to one account from a batch, in cents of the batch currency.
///
/// A Generalumkehr posts a negative amount, so either sum can be negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[doc(alias = "Verkehrszahlen")]
pub struct Turnover {
    /// Soll.
    pub debit: i64,
    /// Haben.
    pub credit: i64,
}

impl Turnover {
    /// `debit − credit`: positive for a debit balance.
    #[must_use]
    pub const fn balance(self) -> i64 {
        self.debit - self.credit
    }
}

/// One booking line: amount, side, account, contra account, Belegdatum and any of DATEV's
/// other fields.
///
/// The constructors take the five fields DATEV requires; the rest are chainable setters
/// named after their use, and [`set`](Self::set) reaches any field by DATEV's number.
/// Nothing is checked until [`Batch::push`](crate::Batch::push), which checks every field
/// against DATEV's rules and the batch's header.
///
/// ```
/// use datev::{Amount, Booking, Date, Side};
///
/// // A sale on account: debtor 10001 debited, revenue 8400 credited.
/// let booking = Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
///     .with_tax_key("3")
///     .with_document("RE-2028-17")
///     .with_text("Rechnung 17, Müller GmbH");
/// assert_eq!(booking.side(), Side::Debit);
/// assert_eq!(booking.get(11), Some("RE-2028-17"));
/// # Ok::<(), datev::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(alias = "Buchungssatz")]
pub struct Booking {
    date: Date,
    row: Row,
    /// The first field `set` refused: a constructor field or one DATEV does not have.
    refused: Option<u8>,
}

impl Booking {
    fn new(side: Side, account: u32, contra: u32, amount: Amount, date: Date) -> Self {
        use core::fmt::Write;
        let mut text = String::new();
        let _ = write!(text, "{amount}|{account}|{contra}|");
        date.write_ttmm(&mut text);
        let mut parts = text.split('|');
        let mut row = Builder::new(text.len(), 5);
        row.push(1, false, parts.next().unwrap_or_default());
        row.push(2, true, side.code());
        row.push(7, false, parts.next().unwrap_or_default());
        row.push(8, false, parts.next().unwrap_or_default());
        row.push(10, false, parts.next().unwrap_or_default());
        Self { date, row: row.finish(), refused: None }
    }

    /// `amount` on the debit side of `account` (Konto, Soll) and the credit side of
    /// `contra` (Gegenkonto, Haben), dated `date` (Belegdatum).
    #[must_use]
    pub fn debit(account: u32, contra: u32, amount: Amount, date: Date) -> Self {
        Self::new(Side::Debit, account, contra, amount, date)
    }

    /// `amount` on the credit side of `account` (Konto, Haben) and the debit side of
    /// `contra` (Gegenkonto, Soll), dated `date` (Belegdatum).
    #[must_use]
    pub fn credit(account: u32, contra: u32, amount: Amount, date: Date) -> Self {
        Self::new(Side::Credit, account, contra, amount, date)
    }

    pub(crate) fn from_row(date: Date, row: Row) -> Self {
        Self { date, row, refused: None }
    }

    fn put(mut self, field: u8, text: &str) -> Self {
        self.row = self.row.with(field, text);
        self
    }

    /// WKZ Umsatz (field 3): the currency of the amount, if not the batch's.
    #[must_use]
    pub fn with_currency(self, currency: Currency) -> Self {
        self.put(3, currency.as_str())
    }

    /// BU-Schlüssel (field 9): the tax key, one to four digits, such as `3` or `9`.
    ///
    /// Empty unless set. An empty key does not stop an *Automatikkonto* — an account DATEV
    /// computes VAT on by itself — from computing tax; key `40` (Aufhebung der Automatik) does.
    #[must_use]
    pub fn with_tax_key(self, key: &str) -> Self {
        self.put(9, key)
    }

    /// Belegfeld 1 (field 11): the document number, up to 36 of `A–Z a–z 0–9 _ $ & % * + - /`.
    /// [`Batch::check`](crate::Batch::check)`(11, number)` tells beforehand.
    #[must_use]
    pub fn with_document(self, number: &str) -> Self {
        self.put(11, number)
    }

    /// Buchungstext (field 14): up to 60 characters, each in the batch's encoding.
    /// [`Batch::check`](crate::Batch::check)`(14, text)` tells beforehand.
    #[must_use]
    pub fn with_text(self, text: &str) -> Self {
        self.put(14, text)
    }

    /// Beleglink (field 20): a link to the document, up to 210 characters.
    #[must_use]
    pub fn with_link(self, link: &str) -> Self {
        self.put(20, link)
    }

    /// KOST1 (field 37): the cost centre, up to 36 characters.
    #[must_use]
    pub fn with_cost_center(self, id: &str) -> Self {
        self.put(37, id)
    }

    /// KOST2 (field 38): the cost object, up to 36 characters.
    #[must_use]
    pub fn with_cost_object(self, id: &str) -> Self {
        self.put(38, id)
    }

    /// Leistungsdatum (field 115) and Datum Zuord. Steuerperiode (field 116): when the service
    /// was rendered, and the date that assigns the booking to a VAT period. DATEV takes them
    /// together.
    #[must_use]
    pub fn with_service_date(self, service: Date, tax_period: Date) -> Self {
        let mut a = String::new();
        let mut b = String::new();
        service.write_ttmmjjjj(&mut a);
        tax_period.write_ttmmjjjj(&mut b);
        self.put(115, &a).put(116, &b)
    }

    /// Generalumkehr (field 118 `1`): this booking reverses an earlier one by posting the
    /// negative amount on the earlier booking's sides; write it with the side opposite to the
    /// original, as for an ordinary reversal.
    #[must_use]
    pub fn with_reversal(self) -> Self {
        self.put(118, "1")
    }

    /// Field `field` (1–125) as DATEV's text, unquoted: `"12,5"` for Kost-Menge, `"31122028"`
    /// for a date. An empty `value` clears the field.
    ///
    /// Fields 1, 2, 7, 8 and 10 belong to the constructor; setting them, or a field the batch
    /// does not have, makes [`Batch::push`](crate::Batch::push) refuse the booking.
    /// [`Batch::check`](crate::Batch::check) checks a value before it is set.
    ///
    /// ```
    /// use datev::{Amount, Booking, Date};
    ///
    /// let booking = Booking::debit(1200, 8400, Amount::cents(5_000), Date::ymd(2028, 2, 1)?)
    ///     .set(39, "12,5"); // Kost-Menge
    /// assert_eq!(booking.get(39), Some("12,5"));
    /// # Ok::<(), datev::Error>(())
    /// ```
    #[must_use]
    pub fn set(mut self, field: u8, value: &str) -> Self {
        if matches!(field, 1 | 2 | 7 | 8 | 10) || field == 0 || usize::from(field) > FIELDS.len() {
            self.refused = self.refused.or(Some(field));
            return self;
        }
        self.put(field, value)
    }

    /// The text of field `field` (1–125), quotes undone; `None` when empty.
    #[must_use]
    pub fn get(&self, field: u8) -> Option<&str> {
        self.row.get(field)
    }

    fn number(&self, field: u8) -> u32 {
        self.get(field).and_then(|t| digits(t.as_bytes())).unwrap_or(0)
    }

    /// Umsatz.
    #[must_use]
    pub fn amount(&self) -> Amount {
        Amount(self.get(1).and_then(check::cents).unwrap_or(0))
    }

    /// Soll/Haben-Kennzeichen.
    #[must_use]
    pub fn side(&self) -> Side {
        if self.get(2) == Some("H") { Side::Credit } else { Side::Debit }
    }

    /// Konto.
    #[must_use]
    pub fn account(&self) -> u32 {
        self.number(7)
    }

    /// Gegenkonto.
    #[must_use]
    pub fn contra(&self) -> u32 {
        self.number(8)
    }

    /// Belegdatum, with the year of the batch's period.
    #[must_use]
    pub fn date(&self) -> Date {
        self.date
    }

    /// WKZ Umsatz, when it is a currency code.
    #[must_use]
    pub fn currency(&self) -> Option<Currency> {
        Currency::new(self.get(3)?).ok()
    }

    /// BU-Schlüssel.
    #[must_use]
    pub fn tax_key(&self) -> Option<&str> {
        self.get(9)
    }

    /// Belegfeld 1.
    #[must_use]
    pub fn document(&self) -> Option<&str> {
        self.get(11)
    }

    /// Buchungstext.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.get(14)
    }

    /// Beleglink.
    #[must_use]
    pub fn link(&self) -> Option<&str> {
        self.get(20)
    }

    /// KOST1.
    #[must_use]
    pub fn cost_center(&self) -> Option<&str> {
        self.get(37)
    }

    /// KOST2.
    #[must_use]
    pub fn cost_object(&self) -> Option<&str> {
        self.get(38)
    }

    /// Leistungsdatum.
    #[must_use]
    pub fn service_date(&self) -> Option<Date> {
        Date::parse_ttmmjjjj(self.get(115)?)
    }

    /// Datum Zuord. Steuerperiode.
    #[must_use]
    pub fn tax_period(&self) -> Option<Date> {
        Date::parse_ttmmjjjj(self.get(116)?)
    }

    /// Whether this is a Generalumkehr (field 118 `1`, or `G` in files read).
    #[must_use]
    pub fn is_reversal(&self) -> bool {
        matches!(self.get(118), Some("1" | "G"))
    }

    pub(crate) fn row(&self) -> &Row {
        &self.row
    }

    pub(crate) fn refused(&self) -> Option<u8> {
        self.refused
    }
}
