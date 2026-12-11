# datev

The DATEV format for Rust.

> Experimental: pre-1.0, the API can change.

Most German bookkeeping ends up with a tax adviser, and the adviser's software imports
booking batches in the DATEV format: an `EXTF` header, then one row per booking from an
account to a counter-account, in Windows-1252. Billing systems, sub-ledgers and shops all
write it, and each writes its own copy. The goal of this crate is one exact writer and
reader for the booking batch (Buchungsstapel), with whole-cent amounts, the header's
fields checked, and every row read back as it was written.

This release reserves the name; it holds no format yet. The booking batch comes in 0.1.

Not affiliated with or endorsed by DATEV eG. DATEV is a trademark of DATEV eG; the format
is described in its public developer documentation, which decides where this crate
differs.

Dual-licensed under MIT or Apache-2.0.
