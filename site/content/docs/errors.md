+++
title = "Errors"
description = "Every datev error: what it means, its message, and how line, field number and DATEV field name are reported."
weight = 50

[extra]
search_title = "datev errors: line, field and DATEV field name"
+++

One type, `Error`, with `line()`, `field()`, `field_name()` and `kind()`. Lines count from the
file's first: 1 is the header, 2 the column headings, 3 the first booking. For `push`, the line
is the one the booking would have; `check` names no line.

```text
line 3, field 11 (Belegfeld 1): ' ' at position 3 is not allowed here
line 1, field 18 (Diktatkürzel): expected two or four capital letters
line 5, field 10 (Belegdatum): outside the period 2028-02-01 – 2028-02-29
field 14 (Buchungstext): longer than 60
```

Messages repeat at most one character of a field, never its content, so they can be logged.
Match on `ErrorKind`; it is `#[non_exhaustive]`.

## Building

| Kind | When |
|---|---|
| `InvalidDate` | `Date::ymd` or `Timestamp::new` of a day or time that does not exist |
| `PeriodOrder` | `Period::new` with the start after the end |
| `Format { expected }` | `Currency::new`, `Amount::from_str`, or a field not in DATEV's form |
| `Required` | a mandatory field is empty |
| `TooLong { max }` | more characters, or integer digits, than the field holds |
| `Character { ch, position }` | a character the field does not take |
| `Unencodable { ch, position }` | a character Windows-1252 has no byte for |
| `ControlCharacter { position }` | a line break, tab or other control character |
| `OutsidePeriod { from, to }` | a Belegdatum outside the header's period |
| `OutsideFiscalYear { start }` | a period not inside the fiscal year |
| `AccountLength { max }` | an account longer than the Sachkontenlänge allows |
| `TooManyBookings` | the 100 000th booking |
| `Constructor` | `set` on field 1, 2, 7, 8 or 10 |
| `NoSuchField { count }` | `set` or `check` on a field the batch's version lacks |
| `Requires { other }` | Leistungsdatum without Datum Zuord. Steuerperiode, or the reverse |

## Reading

| Kind | When |
|---|---|
| `Empty` | no bytes |
| `Encoding` | a UTF-16 or UTF-32 byte order mark |
| `UndefinedByte { byte }` | `0x81 0x8D 0x8F 0x90 0x9D`, which have no Windows-1252 character |
| `InvalidUtf8` | a UTF-8 byte order mark followed by bytes that are not UTF-8 |
| `LineEnding` | a line not ending CR LF, or a lone CR |
| `Quote` | an unbalanced quote, or a quote inside an unquoted field |
| `FieldCount { expected, found }` | a line with the wrong number of fields |
| `MissingHeadings` | the file ends after the header |
| `Unsupported { expected }` | another Kennzeichen, Versionsnummer, Formatkategorie or Formatversion |

## Reconciling

| Kind | When |
|---|---|
| `ForeignWithoutBase` | `turnover` meets a foreign-currency booking without Basis-Umsatz |
