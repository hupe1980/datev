//! The DATEV format for Rust.
//!
//! This release reserves the name and holds no format yet. The first scope (0.1): the
//! booking batch (Buchungsstapel, `EXTF` category 21) written and read exactly, with
//! whole-cent amounts, a checked header and Windows-1252 encoding.
//!
//! Not affiliated with or endorsed by DATEV eG.
#![no_std]
#![forbid(unsafe_code)]
