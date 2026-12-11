//! The value rules of the booking fields, shared by `Batch::read` (DATEV's check program: type
//! and length) and `Batch::push` (that, and the rules of DATEV's format description).

use crate::date::Date;
use crate::error::ErrorKind;
use crate::layout::{FIELDS, Kind};

/// Which rule set applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Reading a file: what DATEV's check program accepts.
    Read,
    /// Pushing a booking: what DATEV's format description allows.
    Write,
}

/// Characters of Belegfeld 1 and 2.
fn document_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || "_$&%*+-/".contains(ch)
}

fn first_bad(text: &str, ok: impl Fn(char) -> bool) -> Option<ErrorKind> {
    text.chars()
        .enumerate()
        .find(|(_, ch)| !ok(*ch))
        .map(|(i, ch)| ErrorKind::Character { ch, position: i + 1 })
}

/// Checks booking field `number` (1–125) holding the non-empty `text`. Field 10 (Belegdatum) is
/// checked against the period by the caller.
pub(crate) fn field(number: u8, text: &str, mode: Mode) -> Result<(), ErrorKind> {
    let Some(spec) = FIELDS.get(usize::from(number).wrapping_sub(1)) else {
        return Err(ErrorKind::NoSuchField { count: FIELDS.len() });
    };
    let write = mode == Mode::Write;
    let len = usize::from(match (mode, number) {
        (Mode::Read, 12) => 36, // Belegfeld 2: the format description's 36, written as 12
        (Mode::Read, 125) => 9, // Abw. Skontokonto: 9 digits read, 8 written
        _ => spec.len,
    });
    match spec.kind {
        Kind::Text => {
            if let Some(kind) = crate::syntax::control(text) {
                return Err(kind);
            }
            if text.chars().count() > len {
                return Err(ErrorKind::TooLong { max: len });
            }
            if write {
                match number {
                    3 | 6 => {
                        if crate::Currency::new(text).is_err() {
                            return Err(ErrorKind::Format { expected: "three capital letters, such as EUR" });
                        }
                    }
                    9 => return first_bad(text, |c| c.is_ascii_digit()).map_or(Ok(()), Err),
                    11 | 12 => return first_bad(text, document_char).map_or(Ok(()), Err),
                    118 if text != "0" && text != "1" => {
                        return Err(ErrorKind::Format { expected: "0 or 1" });
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        Kind::Account => {
            if let Some(kind) = first_bad(text, |c| c.is_ascii_digit()) {
                return Err(kind);
            }
            if text.len() > len {
                return Err(ErrorKind::TooLong { max: len });
            }
            if write && text.bytes().all(|b| b == b'0') {
                return Err(ErrorKind::Format { expected: "an account number other than 0" });
            }
            Ok(())
        }
        Kind::Date => {
            if Date::parse_ttmmjjjj(text).is_none() {
                return Err(ErrorKind::Format { expected: "a date TTMMJJJJ" });
            }
            Ok(())
        }
        Kind::Amount => {
            let dec = usize::from(spec.dec);
            if write && !matches!(text.split_once(','), Some((_, d)) if d.len() == dec) {
                return Err(ErrorKind::Format { expected: "an amount with two decimals, such as 119,00" });
            }
            decimal(text, len, dec)?;
            if write && text.bytes().all(|b| b == b'0' || b == b',') {
                return Err(ErrorKind::Format { expected: "an amount other than 0,00" });
            }
            Ok(())
        }
        Kind::Number if write && number == 4 => {
            // Kurs: 0 < rate < 10 000, two to six decimals.
            if !matches!(text.split_once(','), Some((i, d)) if i.len() <= 4 && (2..=6).contains(&d.len())) {
                return Err(ErrorKind::Format { expected: "a rate such as 0,830000 (two to six decimals)" });
            }
            decimal(text, 4, 6)?;
            if text.bytes().all(|b| b == b'0' || b == b',') {
                return Err(ErrorKind::Format { expected: "a rate other than 0" });
            }
            Ok(())
        }
        Kind::Number => decimal(text, len, usize::from(spec.dec)),
    }
}

/// Digits with an optional decimal comma: at most `int` digits before it, one to `dec` after.
fn decimal(text: &str, int: usize, dec: usize) -> Result<(), ErrorKind> {
    let (whole, fraction) = match text.split_once(',') {
        Some((w, f)) if dec > 0 => (w, Some(f)),
        _ => (text, None),
    };
    if whole.is_empty() || fraction.is_some_and(str::is_empty) {
        return Err(ErrorKind::Format { expected: "digits with a decimal comma, such as 119,00" });
    }
    if let Some(kind) = first_bad(text, |c| c.is_ascii_digit() || (c == ',' && fraction.is_some())) {
        return Err(kind);
    }
    if whole.len() > int {
        return Err(ErrorKind::TooLong { max: int });
    }
    if fraction.is_some_and(|f| f.len() > dec) {
        return Err(ErrorKind::Format { expected: "fewer decimals" });
    }
    Ok(())
}

/// Cents of a checked amount (`119,00`, `64083`, `0,5`).
pub(crate) fn cents(text: &str) -> Option<u64> {
    let (whole, fraction) = text.split_once(',').unwrap_or((text, ""));
    if whole.is_empty() || fraction.len() > 2 {
        return None;
    }
    let whole: u64 = crate::date::digits(whole.as_bytes())?;
    let mut frac: u64 = crate::date::digits(fraction.as_bytes())?;
    if fraction.len() == 1 {
        frac *= 10;
    }
    whole.checked_mul(100)?.checked_add(frac)
}

/// The day and month of a Belegdatum `TTMM` (read also `TMM`).
pub(crate) fn day_month(text: &str) -> Option<(u8, u8)> {
    let b = text.as_bytes();
    if !(3..=4).contains(&b.len()) {
        return None;
    }
    let (day, month) = b.split_at(b.len() - 2);
    Some((crate::date::digits(day)?, crate::date::digits(month)?))
}
