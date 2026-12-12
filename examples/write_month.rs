//! A month of invoices and payments for the tax adviser, written to `EXTF_Rechnungen.csv`.
//!
//! ```sh
//! cargo run --example write_month
//! ```

use datev::{Amount, Batch, Booking, Client, Date, Header, Lock, Period, Timestamp};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let header = Header::new(
        Client::new(29098, 55003),
        Date::ymd(2028, 1, 1)?,
        4,
        Period::month(2028, 2)?,
        Lock::Final,
        Timestamp::new(Date::ymd(2028, 3, 1)?, 9, 30, 0, 0)?,
    )
    .with_description("Rechnungen 02/2028")
    .with_chart("03");

    let mut batch = Batch::new(header)?;
    // Invoices: the debtor (10001, 10002) debited, revenue (8400 in SKR 03) credited.
    let invoices =
        [(10001, 11_900, 3, "RE-2028-17", "Müller GmbH"), (10002, 5_950, 14, "RE-2028-18", "Schulz & Söhne")];
    for (debtor, cents, day, number, name) in invoices {
        batch.push(
            Booking::debit(debtor, 8400, Amount::cents(cents), Date::ymd(2028, 2, day)?)
                .with_document(number)
                .with_text(&format!("Rechnung {number}, {name}")),
        )?;
    }
    // A payment: the bank (1200) debited, the debtor credited.
    batch.push(
        Booking::credit(10001, 1200, Amount::cents(11_900), Date::ymd(2028, 2, 20)?)
            .with_document("RE-2028-17")
            .with_text("Zahlung Müller GmbH"),
    )?;

    // A reference DATEV does not take in Belegfeld 1 is replaced by our own, checked first.
    let reference = "Gutschrift 3/28";
    let document = if batch.check(11, reference).is_ok() { reference } else { "GS-2028-3" };
    batch.push(
        Booking::credit(10002, 8400, Amount::cents(1_190), Date::ymd(2028, 2, 21)?)
            .with_document(document)
            .with_text(reference),
    )?;

    // A wrong booking is refused before anything is written, naming the field.
    let late = Booking::debit(10003, 8400, Amount::cents(100), Date::ymd(2028, 3, 1)?);
    if let Err(error) = batch.push(late) {
        println!("refused: {error}");
    }

    let path = std::env::temp_dir().join("EXTF_Rechnungen.csv");
    std::fs::write(&path, batch.to_bytes())?;
    println!("{} bookings written to {}", batch.bookings().len(), path.display());
    for (account, turnover) in batch.turnover()? {
        println!(
            "{account:>6}  Soll {:>8}  Haben {:>8}",
            Amount::cents(turnover.debit.unsigned_abs()),
            Amount::cents(turnover.credit.unsigned_abs())
        );
    }
    Ok(())
}
