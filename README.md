# Advent of Code 2026

Solutions use Rust and Cargo. Each day is a separate program in `src/bin/`,
starting with `src/bin/day01.rs`. Puzzle inputs go in `inputs/` and are
ignored by Git.

## Build and run

Install Rust with [rustup](https://rustup.rs/) if it is not already installed.
From the project directory:

```sh
cargo run --bin day01 < inputs/day01.txt
cargo test
```

To compare Day 2 solutions, run:

```sh
cargo run --release --bin day02 -- --bench < inputs/day02.txt
```

This prints the average time over 10,000 calls after a short warm-up, excluding
input reading and output. Each call includes its own setup, such as building
the lookup table. Timings are approximate and can vary between runs.
