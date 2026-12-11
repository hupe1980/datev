```rust
let bytes = std::fs::read("EXTF_Buchungsstapel.csv")?;
let batch = Batch::read(&bytes)?;

for b in batch.bookings() {
    println!("{} {} {} {}/{}", b.date(), b.amount(),
        b.side(), b.account(), b.contra());
}
let turnover = batch.turnover()?;       // per account
assert_eq!(batch.to_bytes(), bytes);    // byte for byte
```
