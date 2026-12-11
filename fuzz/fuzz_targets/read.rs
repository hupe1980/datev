//! Any bytes: `Batch::read` never panics, and whatever it reads writes back to the same bytes.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(batch) = datev::Batch::read(bytes) {
        assert_eq!(batch.to_bytes(), bytes);
        let _ = batch.turnover();
        for booking in batch.bookings() {
            let _ = (booking.amount(), booking.date(), booking.service_date(), booking.currency());
        }
    }
});
