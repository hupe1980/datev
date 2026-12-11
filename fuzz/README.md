# Fuzzing

One target, `read`: any bytes into `Batch::read`; it must not panic, and a batch it reads must
write back to the same bytes. Seeds: the files in `tests/data`, DATEV's sample among them.

```sh
cargo install --locked cargo-fuzz
mkdir -p fuzz/corpus/read   # new inputs go here, the seeds stay untouched
cargo +nightly fuzz run read fuzz/corpus/read tests/data -- -max_total_time=60
```
