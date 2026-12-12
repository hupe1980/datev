# datev

[![crates.io](https://img.shields.io/crates/v/datev.svg)](https://crates.io/crates/datev)
[![docs.rs](https://img.shields.io/docsrs/datev)](https://docs.rs/datev)
[![CI](https://github.com/hupe1980/datev/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/datev/actions/workflows/ci.yml)
[![MSRV 1.88](https://img.shields.io/badge/MSRV-1.88-blue)](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/)

Write and read DATEV booking batches (EXTF *Buchungsstapel*) in Rust: the file a German tax
adviser's DATEV imports. Every field is checked against DATEV's rules before it is written;
every file read writes back byte for byte.

```rust
use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};

fn main() -> Result<(), datev::Error> {
    let header = Header::new(
        Client::new(29098, 55003),                            // Beraternummer, Mandantennummer
        Date::ymd(2028, 1, 1)?,                               // WJ-Beginn
        4,                                                    // Sachkontenlänge
        Period::month(2028, 2)?,                              // Datum vom … bis
        Lock::Final,                                          // Festschreibung: no default
        Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?, // Erzeugt am: no clock
    );

    let mut batch = Batch::new(header)?;                      // checks the header
    batch.push(
        Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
            .with_document("RE-2028-17")                      // Belegfeld 1
            .with_text("Rechnung 17, Müller GmbH"),           // Buchungstext
    )?;                                                       // checks the booking
    let bytes = batch.to_bytes();                             // Windows-1252, CR LF

    let read = Batch::read(&bytes)?;                          // EXTF or DTVF, version 9–13
    assert_eq!(read.to_bytes(), bytes);                       // byte for byte
    assert_eq!(read.turnover()?[&8400].credit, 11_900);       // what DATEV posts
    Ok(())
}
```

A wrong value fails where it is pushed, naming the line, DATEV's field number and name, and
never repeating the value:

```text
line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here
```

To pick a fallback instead, ask first with the same rule: `batch.check(11, "Übergabe 7")`
refuses, so write your own `UE-7`.

- **Refused, never repaired**: no truncation, no `?` for a character Windows-1252 lacks, no
  default for Festschreibung.
- **Integer cents**, decimal comma, two decimals. No floats.
- **Windows-1252**, not Latin-1; UTF-8 read when it carries a byte order mark.
- **Reads** EXTF and DTVF, Formatversion 9–13, and keeps every field as written.
- **Total**: the reader never panics, runs in linear time, allocates a small multiple of its
  input; fuzzed.
- `no_std` + `alloc`, no dependency, no `unsafe`. Feature `time` converts dates.

**[Documentation](https://hupe1980.github.io/datev/)** ·
[API reference](https://docs.rs/datev) · [The format](https://hupe1980.github.io/datev/docs/format/)

Not affiliated with or endorsed by DATEV eG. DATEV is a trademark of DATEV eG; the format is
described in its public developer documentation.

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your
option.
