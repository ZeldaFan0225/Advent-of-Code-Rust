# Advent of Code in Rust

Shamelessly ~~stolen~~ borrowed from https://github.com/thunder04/aoc (with permission, of course).

## Usage

```sh
cargo run <year> <...days | all>    # e.g. cargo run 2026 1
cargo run --release 2026 1          # benchmarks only mean something in release
```

Inputs go in `inputs/<year>/<day>.txt` (gitignored).

## Adding a day

1. Copy `src/_year_SLASH_day.rs` to `src/_<year>/<day as word>.rs` (e.g. `src/_2026/two.rs`).
2. Register it in `src/_<year>/mod.rs`:
   ```rust
   crate::export_days! {
       one: P1 == 1234, P2 == 5678   // once you know the answers: checked + benchmarked
       two                           // no answers yet: results are just printed
   }
   ```
3. Drop the input in `inputs/<year>/<day>.txt` and `cargo run <year> <day>`.

A new year needs `pub mod _<year>;` in `src/lib.rs` and a match arm in `src/main.rs`.
