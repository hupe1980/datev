+++
title = "Glossary"
description = "DATEV and German bookkeeping terms in plain English, with the datev API for each: Buchungsstapel, Festschreibung, Sachkontenlänge, Belegfeld, BU-Schlüssel, Generalumkehr and more."
weight = 80

[extra]
search_title = "DATEV glossary: German bookkeeping terms in English"

[[extra.terms]]
term = "Buchungsstapel"
en = "booking batch"
text = "A DATEV file of bookings, Formatkategorie 21. `Batch`."

[[extra.terms]]
term = "EXTF / DTVF"
en = "external / DATEV file"
text = "The header's Kennzeichen: `EXTF` from another program, `DTVF` exported by DATEV. `FileKind`."

[[extra.terms]]
term = "Kopfsatz"
en = "header line"
text = "The first line: format, client, fiscal year, period. `Header`."

[[extra.terms]]
term = "Beraternummer"
en = "adviser number"
text = "The tax adviser's DATEV number, 1001–9 999 999. `Client::adviser`."

[[extra.terms]]
term = "Mandantennummer"
en = "client number"
text = "The adviser's number for the business, 1–99 999. `Client::number`."

[[extra.terms]]
term = "WJ-Beginn"
en = "fiscal year start"
text = "First day of the fiscal year (Wirtschaftsjahr). `Header::fiscal_year_start`."

[[extra.terms]]
term = "Sachkontenlänge"
en = "account length"
text = "Digits of a general-ledger account, usually 4; personal accounts (debtors, creditors) have one more. `Header::account_length`."

[[extra.terms]]
term = "Festschreibung"
en = "lock"
text = "Whether DATEV locks the bookings on import; locked bookings can only be reversed. `Lock`."

[[extra.terms]]
term = "Umsatz"
en = "amount"
text = "The booking amount, always positive; the side gives the direction. `Amount`."

[[extra.terms]]
term = "Soll / Haben"
en = "debit / credit"
text = "The side of the account (field 7) the amount goes to; the contra account gets the other. `Side`."

[[extra.terms]]
term = "Konto / Gegenkonto"
en = "account / contra account"
text = "The two accounts of a booking. `Booking::account`, `Booking::contra`."

[[extra.terms]]
term = "Belegdatum"
en = "document date"
text = "The booking's date, written `TTMM`. `Booking::date`."

[[extra.terms]]
term = "Belegfeld 1"
en = "document number"
text = "Usually the invoice number; up to 36 of A–Z a–z 0–9 _ $ & % * + - /. `with_document`; `check(11, …)` asks first."

[[extra.terms]]
term = "Buchungstext"
en = "booking text"
text = "Free text up to 60 characters. `with_text`."

[[extra.terms]]
term = "BU-Schlüssel"
en = "tax key"
text = "A code telling DATEV how to treat VAT on the booking. `with_tax_key`."

[[extra.terms]]
term = "WKZ"
en = "currency code"
text = "Währungskennzeichen, such as EUR. `Currency`."

[[extra.terms]]
term = "KOST1 / KOST2"
en = "cost centre / cost object"
text = "Cost accounting dimensions. `with_cost_center`, `with_cost_object`."

[[extra.terms]]
term = "Generalumkehr"
en = "general reversal"
text = "A reversal posted as negative amounts on the original sides. `with_reversal`."

[[extra.terms]]
term = "Leistungsdatum"
en = "service date"
text = "When the service was rendered; with Datum Zuord. Steuerperiode, the VAT period. `with_service_date`."

[[extra.terms]]
term = "Sachkontenrahmen"
en = "chart of accounts"
text = "SKR 03 or SKR 04 for most businesses. `with_chart`."

[[extra.terms]]
term = "Verkehrszahlen"
en = "turnover"
text = "Debit and credit totals per account. `Batch::turnover`."

[[extra.terms]]
term = "Prüfprogramm"
en = "check program"
text = "DATEV's free tool that validates DATEV-format files; its field table is the crate's."
+++

German terms as DATEV uses them, in the order a file brings them up, with the type or method
that holds each.
