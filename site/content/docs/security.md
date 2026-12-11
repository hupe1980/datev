+++
title = "Security"
description = "How datev handles untrusted DATEV files and booking texts: a total reader, no injection into the file, no silent changes, error messages without field content."
weight = 70

[extra]
search_title = "Security of DATEV file handling in Rust"
+++

A booking batch moves money. datev treats every input as untrusted.

| Threat | Answer |
|---|---|
| A text that ends its field or line (`";"`, CR LF) to inject a booking | Text is quoted with quotes doubled; control characters are refused on push and on read. |
| A value changed on the way: cut, rounded, `?` for a missing character | Refused with the field and position instead. Amounts are integer cents. |
| A file that crashes or exhausts the reader | No panic, linear time, memory a small multiple of the input; at most 99 999 bookings. Fuzzed in CI. |
| Booking texts leaking into logs through errors | Messages carry at most the one character at fault, never the value. |
| A compromised dependency | None without features; `time` only when asked. `cargo deny` in CI. No `unsafe`. |

## Spreadsheets

A Buchungstext such as `=SUM(…)` is legitimate DATEV text and written as is. If you open
EXTF files in a spreadsheet program, it may interpret such cells as formulas; that is the
spreadsheet's behaviour, not DATEV's. Do not open untrusted batches in one.

## Reporting

Please report vulnerabilities privately through
[GitHub security advisories](https://github.com/hupe1980/datev/security/advisories/new).
