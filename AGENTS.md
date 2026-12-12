# AGENTS.md

Guidance for coding agents (and people) working on `datev`.

## What this is

The DATEV booking batch (Buchungsstapel: `EXTF`, header 700, Formatkategorie 21) as a `no_std`
Rust library: written to DATEV's rules, read from any Formatversion 9–13, byte-identical round
trip. No dependency by default; `time` is optional.

| Path | What |
|---|---|
| `src/batch.rs` | `Batch`: `new`, `push`, `read`, `to_bytes`, `turnover`; the per-row checks |
| `src/header.rs` | `Header`, `Client`, `Period`, `Lock`, `FileKind`; the header checks |
| `src/booking.rs` | `Booking`, `Amount`, `Side`, `Currency`, `Turnover` |
| `src/check.rs` | field rules: what reading accepts, what pushing accepts |
| `src/layout.rs` | the 125 fields (type, length, decimals) from DATEV's check program |
| `src/row.rs` | the compact row: one text buffer, eight bytes per field |
| `src/syntax.rs`, `src/cp1252.rs` | encodings, CR LF, quoting; Windows-1252 both ways |
| `src/date.rs`, `src/error.rs`, `src/interop.rs` | `Date`, `Timestamp`; the error; feature `time` |
| `tests/data/` | DATEV's sample, telco's month, DATEV's field tables, the Windows-1252 table; `NOTICE` |
| `fuzz/` | the `read` target, seeded with the samples |
| `site/` | the documentation site (Zola) |

## Commands

```sh
just ci          # everything CI runs
just test        # all tests, all features
just lint        # fmt, clippy (pedantic), rustdoc, warnings denied
just no-std      # thumbv7em and wasm32 builds
just fuzz        # 60 s on the reader
just bench       # 99 999 bookings read in under a second
just site        # the documentation site, with live reload
```

## Rules

1. **DATEV decides.** The format description and the check program define every rule; DATEV's
   published sample is a test oracle. Where they disagree, one reading is chosen, named on the
   item and on the site's format page; never a switch.
2. **Exact round trip.** A file read writes back byte for byte, fields not modelled included.
3. **Integer cents.** No floats in `src/` (CI greps).
4. **Refuse, never repair.** No truncation, no replacement character, no default for
   Festschreibung. Every error names the field number and DATEV's field name, and the line
   when there is one (`Batch::check` has none); it repeats at most one character of the value.
5. **Total.** The reader never panics, runs in linear time, allocates a small multiple of its
   input (`tests/properties.rs` measures it). Fuzzed.
6. **Small.** No I/O, no clock, no feature without a user.
7. **Published text cites public sources only**: DATEV's developer portal and check program.
