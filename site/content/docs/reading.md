+++
title = "Reading a batch"
description = "Read DATEV EXTF and DTVF booking batches of Formatversion 9 to 13 in Rust, in Windows-1252 or UTF-8, and write them back byte for byte."
weight = 30

[extra]
search_title = "Reading DATEV EXTF and DTVF files in Rust"
+++

## What is read

| | Accepted |
|---|---|
| Kennzeichen | `EXTF` (from other programs) and `DTVF` (exported by DATEV) |
| Header | Versionsnummer 700, Formatkategorie 21 (Buchungsstapel) |
| Formatversion | 9, 10, 11, 12, 13 (120, 121, 122, 124, 125 fields per booking) |
| Encoding | Windows-1252; UTF-8 when the file starts with `EF BB BF` |
| Lines | CR LF after every line, the last included |

Other Formatkategorien (Debitoren/Kreditoren, Sachkontenbeschriftungen …) are refused by name.

## What is checked

What DATEV's check program checks: every field's type and length, the five mandatory fields,
`S` or `H`, accounts within the Sachkontenlänge, the Belegdatum inside the period, the header's
values, at most 99 999 bookings. The reader is more lenient than `push` where DATEV's own files
are: an amount without decimals (`64083`), quoted empty numbers, bare empty texts, a
Generalumkehr `G`, a Leistungsdatum without its tax period.

## Typed and raw access

| Method | Returns |
|---|---|
| `amount()`, `side()`, `account()`, `contra()`, `date()` | the required fields, typed |
| `currency()`, `service_date()`, `tax_period()` | `Option`, typed |
| `tax_key()`, `document()`, `text()`, `link()`, `cost_center()`, `cost_object()` | `Option<&str>` |
| `is_reversal()` | Generalumkehr `1` or `G` |
| `get(n)` | the text of any field, quotes undone |

The Belegdatum has no year in the file (`TTMM`); `date()` is the one day inside the header's
period with that day and month.

`Batch::header()`, `kind()`, `version()` and `encoding()` describe the file.

## Byte for byte

`to_bytes` writes a batch read in its own encoding, version, quoting and heading spelling:
the bytes that came in. You can push further bookings onto a batch read; they are checked
against its header and version.

## UTF-8 without a byte order mark

DATEV reads a file without a byte order mark as Windows-1252, even when it is valid UTF-8.
This crate does the same, so `ä` in such a file reads as `Ã¤`, as DATEV would import it.
Write UTF-8 with the mark, or Windows-1252.
