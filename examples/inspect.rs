//! Reads a booking batch and prints its header, bookings and turnover per account.
//!
//! ```sh
//! cargo run --example inspect -- EXTF_Buchungsstapel.csv
//! ```
//! Without an argument it reads DATEV's published sample.

use datev::Batch;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = match std::env::args_os().nth(1) {
        Some(path) => std::fs::read(path)?,
        None => include_bytes!("../tests/data/EXTF_Buchungsstapel.csv").to_vec(),
    };
    let batch = Batch::read(&bytes)?;
    let header = batch.header();
    let period = header.period();
    println!(
        "{:?} version {}, {:?}, client {}/{}, {} – {}, {:?}, {} bookings",
        batch.kind(),
        batch.version(),
        batch.encoding(),
        header.client().adviser(),
        header.client().number(),
        period.from(),
        period.to(),
        header.lock(),
        batch.bookings().len(),
    );
    for booking in batch.bookings().iter().take(10) {
        println!(
            "{}  {:>12} {}  {:>9} / {:<9} {}",
            booking.date(),
            booking.amount(),
            booking.side(),
            booking.account(),
            booking.contra(),
            booking.text().unwrap_or(""),
        );
    }
    if batch.bookings().len() > 10 {
        println!("…");
    }
    println!("written back byte for byte: {}", batch.to_bytes() == bytes);
    Ok(())
}
