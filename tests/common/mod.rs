//! Shared helpers.
#![allow(dead_code)]

use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};

pub fn date(y: u16, m: u8, d: u8) -> Date {
    Date::ymd(y, m, d).unwrap()
}

/// February 2028 for client 29098/55003, Sachkontenlänge 4, calendar fiscal year.
pub fn header() -> Header {
    Header::new(
        Client::new(29098, 55003),
        date(2028, 1, 1),
        4,
        Period::month(2028, 2).unwrap(),
        Lock::Final,
        Timestamp::new(date(2028, 3, 1), 9, 30, 0, 0).unwrap(),
    )
}

pub fn batch() -> Batch {
    Batch::new(header()).unwrap()
}

pub fn booking() -> Booking {
    Booking::debit(10001, 8400, Amount::cents(11_900), date(2028, 2, 3))
}

/// The fields of line `line` (1-based) of `bytes`, decoded as Windows-1252 (ASCII here).
pub fn fields(bytes: &[u8], line: usize) -> Vec<String> {
    let text: String = bytes.iter().map(|b| char::from(*b)).collect();
    let row = text.split("\r\n").nth(line - 1).unwrap().to_owned();
    split(&row)
}

/// Splits a line at `;` outside quotes, keeping the quotes.
pub fn split(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for ch in line.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                out.last_mut().unwrap().push(ch);
            }
            ';' if !quoted => out.push(String::new()),
            _ => out.last_mut().unwrap().push(ch),
        }
    }
    out
}
