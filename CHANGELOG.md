# Changelog

## 0.2.0 (2026-12-12)

- `Batch::check(field, text)`: whether `push` would take a value in one booking field of this
  batch, with the same rule; the error names the field and no line.
- Breaking: for a booking with several faults, `push` and `read` report the fault in the
  lowest field number first.

## 0.1.0 (2026-12-11)

The booking batch (EXTF Buchungsstapel, Formatkategorie 21).

- `Batch::new`, `Batch::push`, `Batch::to_bytes`: Formatversion 13, Windows-1252, CR LF; every
  header and booking field checked against DATEV's rules, errors naming line, field number and
  field name.
- `Batch::read`: EXTF and DTVF, Formatversion 9–13, Windows-1252 or UTF-8 with byte order
  mark; byte-identical round trip.
- `Batch::turnover`: debit and credit per account, Generalumkehr and foreign currency.
- Feature `time`: conversions for `Date` and `Timestamp`.

## 0.0.1 (2026-12-11)

- The name, reserved.
