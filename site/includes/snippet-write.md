```rust
let header = Header::new(
    Client::new(29098, 55003),       // Berater, Mandant
    Date::ymd(2028, 1, 1)?,          // WJ-Beginn
    4,                               // Sachkontenlänge
    Period::month(2028, 2)?,         // Datum vom … bis
    Lock::Final,                     // Festschreibung
    Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?,
);
let mut batch = Batch::new(header)?;
batch.push(
    Booking::debit(10001, 8400, Amount::cents(11_900), Date::ymd(2028, 2, 29)?)
        .with_document("RE-2028-17")
        .with_text("Rechnung 17"),
)?;
std::fs::write("EXTF_Rechnungen.csv", batch.to_bytes())?;
```
