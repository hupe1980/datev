# Changelog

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
