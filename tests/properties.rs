//! Properties: generated batches round-trip; the reader is linear in time and memory.
//!
//! The one `unsafe` in the repository: a counting allocator, test-only. The library forbids it.
#![allow(unsafe_code)]
#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss, clippy::type_complexity)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use common::{batch, date};
use datev::{Amount, Batch, Booking};

/// Counts the bytes currently allocated and the peak.
struct Counting;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// Held by the tests that measure, so they do not count each other.
static MEASURING: std::sync::Mutex<()> = std::sync::Mutex::new(());

// SAFETY: forwards to the system allocator and only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = CURRENT.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(now, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn text(&mut self, alphabet: &[char], max: u64) -> String {
        (0..self.below(max + 1)).map(|_| alphabet[self.below(alphabet.len() as u64) as usize]).collect()
    }
}

#[test]
fn generated_batches_round_trip() {
    let _guard = MEASURING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let text: Vec<char> = "abcXYZ019 \"';,.-/äöüß€„“–".chars().collect();
    let document: Vec<char> = "AZaz09_$&%*+-/".chars().collect();
    let mut rng = Rng(0x2028_0229);
    for _ in 0..200 {
        let mut batch = batch();
        for _ in 0..rng.below(20) {
            let amount = Amount::cents(1 + rng.below(999_999_999_999));
            let day = date(2028, 2, 1 + rng.below(29) as u8);
            let (account, contra) = (1 + rng.below(99_999) as u32, 1 + rng.below(9_999) as u32);
            let mut booking = if rng.below(2) == 0 {
                Booking::debit(account, contra, amount, day)
            } else {
                Booking::credit(account, contra, amount, day)
            };
            booking = booking.with_text(&rng.text(&text, 60)).with_document(&rng.text(&document, 36));
            if rng.below(4) == 0 {
                booking = booking.with_reversal();
            }
            batch.push(booking).unwrap();
        }
        let bytes = batch.to_bytes();
        let read = Batch::read(&bytes).unwrap();
        assert_eq!(read.bookings(), batch.bookings());
        assert_eq!(read.to_bytes(), bytes);
    }
}

/// Peak allocation and time of reading `input`.
fn measure(input: &[u8]) -> (usize, Duration) {
    let base = CURRENT.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    let start = Instant::now();
    let _ = std::hint::black_box(Batch::read(std::hint::black_box(input)));
    (PEAK.load(Ordering::Relaxed).saturating_sub(base), start.elapsed())
}

fn header_and_headings() -> Vec<u8> {
    let bytes = batch().to_bytes();
    let end = bytes.windows(2).enumerate().filter(|(_, w)| *w == b"\r\n").nth(1).unwrap().0 + 2;
    bytes[..end].to_vec()
}

#[test]
fn the_reader_is_linear_on_adversarial_input() {
    let _guard = MEASURING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let prefix = header_and_headings();
    let shapes: [(&str, fn(usize) -> Vec<u8>); 4] = [
        ("one long quoted field", |n| [b"\"".as_slice(), &vec![b'a'; n], b"\"\r\n"].concat()),
        ("only semicolons", |n| [vec![b';'; n], b"\r\n".to_vec()].concat()),
        ("only quotes", |n| vec![b'"'; n]),
        ("many short lines", |n| b"1;\r\n".repeat(n / 4)),
    ];
    for (name, shape) in shapes {
        for with_header in [false, true] {
            let input = |n: usize| {
                let body = shape(n);
                if with_header { [prefix.clone(), body].concat() } else { body }
            };
            let (two, four) = (input(2 << 20), input(4 << 20));
            let (mut m2, mut m4) = (measure(&two), measure(&four));
            // Best of three against scheduler noise.
            for _ in 0..2 {
                let (a, b) = (measure(&two), measure(&four));
                m2 = (m2.0.min(a.0), m2.1.min(a.1));
                m4 = (m4.0.min(b.0), m4.1.min(b.1));
            }
            assert!(m4.0 <= 8 * four.len(), "{name}: peak {} for {} bytes", m4.0, four.len());
            assert!(m4.0 as f64 <= 2.5 * m2.0.max(1) as f64, "{name}: memory {} vs {}", m4.0, m2.0);
            let slack = Duration::from_millis(5);
            assert!(m4.1 <= m2.1 * 5 / 2 + slack, "{name}: time {:?} vs {:?}", m4.1, m2.1);
        }
    }
}

/// Rows DATEV accepts that maximise stored fields per input byte.
#[test]
fn valid_rows_stay_within_eight_times_their_size() {
    let _guard = MEASURING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let prefix = header_and_headings();
    let telco = b"100,00;\"S\";\"EUR\";;;;10001;8000;;0302;\"1\"".to_vec();
    let mut bare = telco.clone();
    bare.extend(std::iter::repeat_n(b';', 125 - 11));
    bare.extend_from_slice(b"\r\n");
    // Every field that takes a one-character value has one.
    let dates: Vec<u8> = include_str!("data/layout-v13.tsv")
        .lines()
        .filter(|l| l.split('\t').nth(2) == Some("Datum"))
        .map(|l| l.split('\t').next().unwrap().parse().unwrap())
        .collect();
    let dense: Vec<String> = (1..=125u8)
        .map(|f| match f {
            2 => "\"S\"".into(),
            10 => "0302".into(),
            3 | 6 | 118 => "\"\"".into(),
            _ if dates.contains(&f) => "03022028".into(),
            _ => "1".into(),
        })
        .collect();
    let dense = format!("{}\r\n", dense.join(";")).into_bytes();
    for (name, row) in [("bare empties", bare), ("one-character fields", dense)] {
        let mut input = prefix.clone();
        while input.len() < 4 << 20 {
            input.extend_from_slice(&row);
        }
        Batch::read(&input).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (peak, _) = measure(&input);
        assert!(peak <= 8 * input.len(), "{name}: peak {:.1}× the input", peak as f64 / input.len() as f64);
    }
}

#[test]
#[ignore = "timing; run with --release --ignored"]
fn a_full_batch_reads_in_under_a_second() {
    let mut batch = batch();
    for i in 0..99_999u32 {
        batch
            .push(
                Booking::debit(
                    10_000 + i % 90_000,
                    8400,
                    Amount::cents(u64::from(i) + 1),
                    date(2028, 2, 1 + (i % 29) as u8),
                )
                .with_document("RE-2028-17")
                .with_text("Rechnung 17, Müller GmbH"),
            )
            .unwrap();
    }
    let bytes = batch.to_bytes();
    let start = Instant::now();
    let read = Batch::read(&bytes).unwrap();
    let elapsed = start.elapsed();
    assert_eq!(read.bookings().len(), 99_999);
    assert!(elapsed < Duration::from_secs(1), "{elapsed:?} for {} MB", bytes.len() >> 20);
}
