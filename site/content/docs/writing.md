+++
title = "Writing a batch"
description = "The DATEV header and booking fields datev writes, the setters for each, and every rule Batch::new, Batch::push and Batch::check apply."
weight = 20

[extra]
search_title = "Writing a DATEV Buchungsstapel: header, bookings, checks"
+++

## The header

`Header::new` takes the six values DATEV needs and that no default can supply:

| Argument | Field | Checked by `Batch::new` |
|---|---|---|
| `Client::new(adviser, client)` | 11 Beraternummer, 12 Mandantennummer | 1001–9 999 999; 1–99 999 |
| `fiscal_year_start` | 13 WJ-Beginn | first day of a month, 2000–2099 |
| `account_length` | 14 Sachkontenlänge | 4–8 |
| `period` | 15 Datum vom, 16 Datum bis | inside one fiscal year |
| `lock` | 21 Festschreibung | `Lock::Final` → 1, `Lock::Open` → 0 |
| `created` | 6 Erzeugt am | 2000–2099, to the millisecond |

Optional, chainable:

| Setter | Field | Rule |
|---|---|---|
| `with_description` | 17 Bezeichnung | ≤ 30 characters |
| `with_origin` | 8 Herkunft | ≤ 2 of `A–Z a–z 0–9 _` |
| `with_exported_by` | 9 Exportiert von | ≤ 25 characters |
| `with_dictation` | 18 Diktatkürzel | 2 or 4 capitals |
| `with_chart` | 27 Sachkontenrahmen | 2 or 4 digits, e.g. `03` |
| `with_currency` | 22 WKZ | three capitals; `EUR` unless set |
| `with_application_info` | 31 Anwendungsinformation | ≤ 16 characters |

Every character must exist in Windows-1252; control characters are refused.

## A booking

`Booking::debit(account, contra, amount, date)` and `Booking::credit(…)` fill the five
fields DATEV requires: 1 Umsatz, 2 Soll/Haben-Kennzeichen, 7 Konto, 8 Gegenkonto,
10 Belegdatum. The rest:

| Setter | Field | Rule on `push` |
|---|---|---|
| `with_currency` | 3 WKZ Umsatz | three capitals |
| `with_tax_key` | 9 BU-Schlüssel | 1–4 digits, written as given |
| `with_document` | 11 Belegfeld 1 | ≤ 36 of `A–Z a–z 0–9 _ $ & % * + - /` |
| `with_text` | 14 Buchungstext | ≤ 60 characters |
| `with_link` | 20 Beleglink | ≤ 210 characters |
| `with_cost_center` | 37 KOST1 | ≤ 36 characters |
| `with_cost_object` | 38 KOST2 | ≤ 36 characters |
| `with_service_date(service, tax_period)` | 115 Leistungsdatum, 116 Datum Zuord. Steuerperiode | both or neither |
| `with_reversal` | 118 Generalumkehr | `1` |
| `set(n, text)` | any other field | its type and length |

`set` takes DATEV's text: `set(39, "12,5")` for Kost-Menge, `set(104, "03022028")` for a
date. An empty text clears a field. Fields 1, 2, 7, 8 and 10 belong to the constructor; setting
them makes `push` fail.

## Tax keys and automatic accounts

The BU-Schlüssel stays empty unless set. In most charts, revenue and expense accounts such as
8400 are *Automatikkonten*: DATEV computes VAT on them by itself, key or not. If your system
books the VAT itself, either map to accounts without automatic tax, or set key `40`
(Aufhebung der Automatik) so DATEV does not compute it twice. Agree the mapping with the
adviser.

## One row per total or per document

The writer does not care how fine the rows are. A summary — one row per day, account and
contra account — is small and what the adviser reconciles; one row per invoice lets the adviser
drill down to the document in DATEV. Both are pushes of `Booking`:

```rust
// Per total: the day's invoices on 10000 (receivables) against 8400.
batch.push(Booking::debit(10000, 8400, Amount::cents(day_total), day).with_document("UEB-7"))?;

// Per document: one row each, the invoice number in Belegfeld 1.
for invoice in &invoices {
    batch.push(
        Booking::debit(10000, 8400, Amount::cents(invoice.cents), invoice.date)
            .with_document(&invoice.number)
            .with_text(&invoice.customer),
    )?;
}
```

Belegfeld 1 takes only `A–Z a–z 0–9 _ $ & % * + - /`: `UEB-7`, not `Übergabe 7`. Put prose in
the Buchungstext.

## Check a value before you push

`batch.check(field, text)` applies `push`'s rule for one field of this batch, so you can pick a
fallback per field instead of copying DATEV's rules:

```rust
let document = if batch.check(11, reference).is_ok() { reference } else { "UE-7" };
let text = if batch.check(14, &name).is_ok() { name.as_str() } else { "Übergabe 7" };
```

The batch decides: its encoding (a batch read from UTF-8 takes `ł`, a new one does not), its
Sachkontenlänge for fields 7 and 8, its period for field 10 (`TTMM`). Empty text is fine except
for fields 1, 2, 7, 8 and 10. Leistungsdatum and Datum Zuord. Steuerperiode belong together;
only `push` sees both.

## What push checks

- the amount: 0,01 to 9 999 999 999,99;
- the accounts: not 0, at most Sachkontenlänge + 1 digits (personal accounts are one longer);
- the Belegdatum: inside Datum vom … Datum bis;
- every field: DATEV's type, length and characters; every character in Windows-1252 — the
  same rules as `check`;
- the batch: at most 99 999 bookings.

The first failure is the error, with the line the booking would have. A refused booking leaves
the batch unchanged.

## What to_bytes writes

Header, DATEV's 125 column headings, one line per booking; CR LF after each line, the last
included; text fields quoted with quotes doubled, empty text fields as `""`, empty numbers as
nothing; Windows-1252. It cannot fail: everything was checked on the way in.
