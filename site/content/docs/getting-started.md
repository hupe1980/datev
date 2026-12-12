+++
title = "Getting started"
description = "Install datev, write a month of bookings as a DATEV EXTF file, and read one back."
weight = 10

[extra]
search_title = "Getting started: DATEV EXTF export in Rust"
+++

## Install

```sh
cargo add datev
```

Rust 1.88 or newer. `no_std` with `alloc`; no dependency. The optional `time` feature converts
`Date` and `Timestamp` to and from the [`time`](https://docs.rs/time) crate.

## Write a month

```rust
use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};

let header = Header::new(
    Client::new(29098, 55003),                            // Beraternummer, Mandantennummer
    Date::ymd(2028, 1, 1)?,                               // WJ-Beginn
    4,                                                    // Sachkontenlänge
    Period::month(2028, 2)?,                              // Datum vom … bis
    Lock::Final,                                          // Festschreibung
    Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?, // Erzeugt am
)
.with_description("Rechnungen 02/2028");

let mut batch = Batch::new(header)?;
batch.push(
    Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
        .with_tax_key("3")
        .with_document("RE-2028-17")
        .with_text("Rechnung 17, Müller GmbH"),
)?;
std::fs::write("EXTF_Rechnungen_2028-02.csv", batch.to_bytes())?;
```

Ask the tax adviser for the five header values: Beraternummer and Mandantennummer, the first
day of the fiscal year, the account length of their chart (usually 4), and whether the bookings
are to be locked on import. DATEV's upload expects a file name starting with `EXTF_`.

`Booking::debit(account, contra, …)` puts the amount on the debit side of `account` and the
credit side of `contra`; `Booking::credit` the other way round.

## Read a file

```rust
use datev::Batch;

let bytes = std::fs::read("EXTF_Buchungsstapel.csv")?;
let batch = Batch::read(&bytes)?;
for booking in batch.bookings() {
    println!("{} {} {} {} / {}", booking.date(), booking.amount(), booking.side(),
        booking.account(), booking.contra());
}
assert_eq!(batch.to_bytes(), bytes);
```

## When something is wrong

`Batch::new` and `Batch::push` return the first problem, and the batch stays as it was:

```text
line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here
```

To choose a fallback before pushing, ask `batch.check(11, reference)`: the same rule, without
a booking. See [Errors](@/docs/errors.md) for every kind.

## Examples

```sh
cargo run --example write_month           # invoices and a payment, then the turnover
cargo run --example inspect -- FILE.csv   # header, bookings, round trip of any file
```
