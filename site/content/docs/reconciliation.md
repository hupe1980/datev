+++
title = "Reconciliation"
description = "Turnover per account from a DATEV booking batch: what DATEV posts on each side, with Generalumkehr and foreign currency, in integer cents."
weight = 40

[extra]
search_title = "Reconciling a DATEV batch: turnover per account"
+++

`Batch::turnover()` returns what DATEV will post per account, in cents of the batch currency:

```rust
let turnover = batch.turnover()?;          // BTreeMap<u32, Turnover>
let bank = turnover[&1200];
println!("debit {} credit {} balance {}", bank.debit, bank.credit, bank.balance());
```

Compare it with your own ledger before handing over, or with the adviser's Summen- und
Saldenliste afterwards.

## The rules

- A booking posts its amount on its side of the account and the other side of the contra
  account.
- A **Generalumkehr** posts the negative amount on the opposite sides: the sides of the booking
  it reverses. Debit and credit totals shrink instead of both growing, as DATEV shows them.
- A booking in another currency (field 3) counts with its Basis-Umsatz (field 5) when field 6
  names the batch currency; without one, `turnover` returns `ForeignWithoutBase` with the line.

```rust
batch.push(Booking::debit(1200, 8400, Amount::cents(10_000), day))?;
batch.push(Booking::credit(1200, 8400, Amount::cents(2_500), day).with_reversal())?;
// 1200: debit 7 500, credit 0 — not debit 10 000, credit 2 500
```
