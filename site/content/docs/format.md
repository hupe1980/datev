+++
title = "The format"
description = "The DATEV-Format booking batch (EXTF Buchungsstapel) explained: lines, header fields, booking fields, encoding, and the readings datev follows where DATEV's documents disagree."
weight = 60

[extra]
search_title = "DATEV EXTF Buchungsstapel format explained"
+++

The DATEV format is how accounting data enters DATEV, the software most German tax advisers
use. A *Buchungsstapel* (booking batch, Formatkategorie 21) carries bookings: who owes whom
how much, on which accounts, on which day. DATEV publishes the format on its
[developer portal](https://developer.datev.de/de/file-formats/details/datev-format/format-description/booking-batch) together
with a check program (*Prüfprogramm*) and sample files; datev follows them.

## Lines

1. **Header**: 31 fields, starting `"EXTF";700;21;"Buchungsstapel";13`. `EXTF` marks a file
   from another program, `DTVF` one DATEV exported; 700 is the header version, 21 the category,
   13 the Formatversion.
2. **Column headings**: the names of the booking fields, informational.
3. **Bookings**: one per line, 125 fields in Formatversion 13. Versions 9 to 12 have 120 to 124:
   the same fields, fewer at the end.

Fields are separated by `;`. Text fields are quoted, a quote inside doubled (`""`); numbers and
dates are bare. Decimal comma, no thousands separator. Every line ends CR LF. The character set
is Windows-1252, or UTF-8 with a byte order mark. At most 99 999 bookings per batch.

## Header fields

| # | Field | Example | |
|---|---|---|---|
| 1 | Kennzeichen | `"EXTF"` | |
| 2–5 | Versionsnummer, Formatkategorie, Formatname, Formatversion | `700;21;"Buchungsstapel";13` | fixed |
| 6 | Erzeugt am | `20280301093000000` | YYYYMMDDHHMMSSmmm |
| 8, 9 | Herkunft, Exportiert von | `"RE"`, `"billing"` | optional |
| 11, 12 | Beraternummer, Mandantennummer | `29098;55003` | the adviser and client |
| 13 | WJ-Beginn | `20280101` | fiscal year start |
| 14 | Sachkontenlänge | `4` | digits of a general-ledger account |
| 15, 16 | Datum vom, Datum bis | `20280201;20280229` | the period |
| 17, 18 | Bezeichnung, Diktatkürzel | `"Rechnungen 02/2028"` | optional |
| 19, 20 | Buchungstyp, Rechnungslegungszweck | `1;0` | financial accounting |
| 21 | Festschreibung | `1` | lock on import |
| 22 | WKZ | `"EUR"` | batch currency |
| 27 | Sachkontenrahmen | `"03"` | chart of accounts |
| 31 | Anwendungsinformation | `""` | optional |

## Booking fields that matter most

| # | Field | Type | |
|---|---|---|---|
| 1 | Umsatz | amount 10,2 | always positive |
| 2 | Soll/Haben-Kennzeichen | `S` / `H` | side of field 7 |
| 3 | WKZ Umsatz | text 3 | currency, if not the batch's |
| 4–6 | Kurs, Basis-Umsatz, WKZ Basis-Umsatz | | foreign currency |
| 7, 8 | Konto, Gegenkonto | account | |
| 9 | BU-Schlüssel | text 4 | tax key |
| 10 | Belegdatum | `TTMM` | year from the period |
| 11, 12 | Belegfeld 1, 2 | text 36, 12 | document number |
| 14 | Buchungstext | text 60 | |
| 20 | Beleglink | text 210 | link to the document |
| 37, 38 | KOST1, KOST2 | text 36 | cost centre, cost object |
| 115, 116 | Leistungsdatum, Datum Zuord. Steuerperiode | date | |
| 118 | Generalumkehr | `0` / `1` | reversal |

All 125 fields, with types and lengths from the check program, are reachable by number with
`Booking::get` and `Booking::set`; `Error::field_name` names any of them.

## Where DATEV's documents disagree

The format description, the check program and DATEV's sample file do not always agree. datev
follows one reading in each case:

| Question | Reading |
|---|---|
| Year of the Belegdatum | the day inside Datum vom … Datum bis; the description's "from field 13" is wrong for fiscal years not starting in January |
| Kurs below 1 | allowed, 2–6 decimals (the sample writes `0,830000`; the description's pattern forbids it) |
| BU-Schlüssel width | 1–4 digits, as written (the sample has `"3"` and `"40"`; the pattern says 4) |
| Belegfeld 2 length | 12 on writing (check program), 36 on reading (description) |
| Abw. Skontokonto | 8 digits on writing, 9 on reading |
| Generalumkehr | written `1`; `G` read too (the description names both) |
| Amount without decimals | read (the sample has `64083`), always written with two |
| Empty fields | text `""`, numbers nothing; anything read is kept as written |
| UTF-8 without byte order mark | Windows-1252, as DATEV reads it (the sample is such a file) |

## Sources

- DATEV eG, [DATEV-Format: Buchungsstapel](https://developer.datev.de/de/file-formats/details/datev-format/format-description/booking-batch), format description.
- DATEV eG, [DATEV-Format Prüfprogramm](https://developer.datev.de/assets/Datev_Format_Pruefprogramm_2_2_3_0_76439824cb.zip) 2.2.3.0: field tables for Formatversion 9–13.
- DATEV eG, [Musterdaten DATEV-Format](https://developer.datev.de/assets/Musterdaten_DATEV_Format_0_7f9322b9cc.zip): the sample batch, read and written back byte for byte in the crate's tests.
