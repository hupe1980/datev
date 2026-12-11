//! DATEV's published sample and telco's file: read, typed access, byte-identical round trip.

use datev::{Amount, Batch, Encoding, FileKind, Side};

const SAMPLE: &[u8] = include_bytes!("data/EXTF_Buchungsstapel.csv");
const TELCO: &[u8] = include_bytes!("data/telco_EXTF_example.csv");

#[test]
fn datev_sample_round_trips_byte_for_byte() {
    let batch = Batch::read(SAMPLE).unwrap();
    assert_eq!(batch.kind(), FileKind::Extf);
    assert_eq!(batch.version(), 13);
    assert_eq!(batch.encoding(), Encoding::Windows1252);
    assert_eq!(batch.bookings().len(), 54);
    assert_eq!(batch.to_bytes(), SAMPLE);
}

#[test]
fn telco_round_trips_byte_for_byte() {
    let batch = Batch::read(TELCO).unwrap();
    assert_eq!(batch.to_bytes(), TELCO);
    let first = &batch.bookings()[0];
    assert_eq!(first.amount(), Amount::cents(10_000));
    assert_eq!(first.side(), Side::Debit);
    assert_eq!((first.account(), first.contra()), (10001, 8000));
}
