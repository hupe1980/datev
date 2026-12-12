//! The DATEV format for Rust: booking batches (Buchungsstapel) written and read exactly.
//!
//! German bookkeeping ends with a tax adviser, and the adviser's DATEV imports bookings as a
//! *Buchungsstapel*: a header line, the column headings, then one line per booking from an
//! account to a contra account. This crate writes that file the way DATEV's format
//! description defines it — header 700, Formatkategorie 21, Formatversion 13, Windows-1252,
//! CR LF — and reads every booking batch DATEV and others write, Formatversion 9 to 13, back
//! to the byte.
//!
//! ```
//! use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};
//!
//! let header = Header::new(
//!     Client::new(29098, 55003),                              // Beraternummer, Mandantennummer
//!     Date::ymd(2028, 1, 1)?,                                 // WJ-Beginn
//!     4,                                                      // Sachkontenlänge
//!     Period::month(2028, 2)?,                                // Datum vom … bis
//!     Lock::Final,                                            // Festschreibung: no default
//!     Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?,   // Erzeugt am: no clock
//! )
//! .with_description("Rechnungen 02/2028");
//!
//! let mut batch = Batch::new(header)?;                        // checks the header
//! batch.push(
//!     Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
//!         .with_tax_key("3")                                  // BU-Schlüssel
//!         .with_document("RE-2028-17")                        // Belegfeld 1
//!         .with_text("Rechnung 17, Müller GmbH"),             // Buchungstext
//! )?;                                                         // checks the booking
//! let bytes: Vec<u8> = batch.to_bytes();                      // Windows-1252, CR LF
//!
//! let read = Batch::read(&bytes)?;
//! assert_eq!(read.to_bytes(), bytes);                         // byte for byte
//! assert_eq!(read.turnover()?[&8400].credit, 11_900);         // what DATEV posts
//! # Ok::<(), datev::Error>(())
//! ```
//!
//! # Two calls check everything
//!
//! [`Batch::new`] checks the header, [`Batch::push`] checks a booking against it; the
//! constructors and setters of [`Header`] and [`Booking`] only collect. A refusal names the
//! line the booking will have, DATEV's field number and name, and what DATEV expects:
//!
//! ```text
//! line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here
//! line 3, field 10 (Belegdatum): outside the period 2028-02-01 – 2028-02-29
//! ```
//!
//! [`Batch::check`] asks the same of one value before it is pushed, so a caller can pick a
//! fallback per field: `if batch.check(11, reference).is_ok() { reference } else { "UE-7" }`.
//!
//! Nothing is repaired: a text is never cut, a character Windows-1252 lacks is never replaced,
//! and Festschreibung has no default. [`Batch::to_bytes`] cannot fail.
//!
//! # Reading
//!
//! [`Batch::read`] takes `EXTF` and `DTVF` files, Formatversion 9 to 13, in Windows-1252 or in
//! UTF-8 with a byte order mark (without one, DATEV reads Windows-1252, and so does this
//! crate). It checks what DATEV's check program checks and keeps every field as written, so
//! the file writes back byte-identical — DATEV's own quirks included. Typed getters cover the
//! common fields, [`Booking::get`] every field by number.
//!
//! The reader is total: it never panics, and its time and memory grow linearly with the input.
//!
//! # Features
//!
//! - `time`: conversions between [`Date`], [`Timestamp`] and the `time` crate's `Date`,
//!   `PrimitiveDateTime`.
//!
//! `no_std` with `alloc`; no dependency by default; no `unsafe`.
//!
//! Not affiliated with or endorsed by DATEV eG. DATEV is a trademark of DATEV eG; the format
//! is described in its public developer documentation, which decides where this crate differs.
#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod batch;
mod booking;
mod check;
mod cp1252;
mod date;
mod error;
mod header;
#[cfg(feature = "time")]
mod interop;
mod layout;
mod row;
mod syntax;

pub use batch::Batch;
pub use booking::{Amount, Booking, Currency, Side, Turnover};
pub use date::{Date, Timestamp};
pub use error::{Error, ErrorKind, Result};
pub use header::{Client, FileKind, Header, Lock, Period};
pub use syntax::Encoding;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
