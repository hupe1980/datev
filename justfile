# CI sets this for every job; a local gate that does not deny warnings cannot reproduce it.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint no-std no-floats hack examples deny msrv site-build

# Missing tools, each with the command that installs it.
doctor:
    #!/usr/bin/env bash
    missing=0
    check() { if ! eval "$2" >/dev/null 2>&1; then echo "missing: $1 — install with: $3"; missing=1; fi; }
    check "Rust (stable)"     "cargo --version"                  "https://rustup.rs"
    check "Rust 1.88 (MSRV)"  "rustup run 1.88 cargo --version"  "rustup toolchain install 1.88"
    check "Rust nightly"      "rustup run nightly cargo --version" "rustup toolchain install nightly"
    check "thumbv7em target"  "rustup target list --installed | grep -q thumbv7em-none-eabihf" "rustup target add thumbv7em-none-eabihf"
    check "wasm32 target"     "rustup target list --installed | grep -q wasm32-unknown-unknown" "rustup target add wasm32-unknown-unknown"
    check "cargo-deny"        "cargo deny --version"             "cargo install --locked cargo-deny"
    check "cargo-hack"        "cargo hack --version"             "cargo install --locked cargo-hack"
    check "cargo-fuzz"        "cargo fuzz --version"             "cargo install --locked cargo-fuzz"
    check "zola (site)"       "zola --version"                   "https://www.getzola.org/documentation/getting-started/installation/"
    [ $missing = 0 ] && echo "all tools present"

test:
    cargo test --all-features

# The timing test: a full batch of 99 999 bookings read in under a second.
bench:
    cargo test --release --all-features --test properties -- --ignored

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
    # As docs.rs builds it, with its nightly-only features.
    RUSTC_BOOTSTRAP=1 RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo doc --no-deps --all-features --target-dir target/docsrs

fmt:
    cargo fmt --all

# Without std, on a microcontroller and on the web.
no-std:
    cargo build --lib --target thumbv7em-none-eabihf
    cargo build --lib --target thumbv7em-none-eabihf --features time
    cargo build --lib --target wasm32-unknown-unknown

# Money is integer cents: no floating-point type anywhere in the library.
no-floats:
    ! grep -rnwE 'f32|f64' src/

# Every feature on its own.
hack:
    cargo hack check --each-feature --no-dev-deps

examples:
    cargo run --example write_month
    cargo run --example inspect

deny:
    cargo deny check

# The declared minimum toolchain builds the library with every feature.
msrv:
    cargo +1.88 build --lib --all-features

# The reader on any bytes, seeded with DATEV's sample; 60 seconds by default.
fuzz seconds="60":
    cargo +nightly fuzz run read fuzz/corpus/read tests/data -- -max_total_time={{seconds}}

# The documentation site, served with live reload.
site:
    zola --root site serve

# The site built with its internal links checked, as the Pages workflow builds it.
site-build:
    zola --root site build
