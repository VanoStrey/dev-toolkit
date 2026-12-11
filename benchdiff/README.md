# benchdiff

Fast CLI command benchmarker & statistical A/B regression comparator.

## Features

- Runs one or more shell commands (`sh -c`) with configurable `--warmup` and `--runs`.
- Computes `min`, `median`, `p95`, `max`, `mean`, and `stddev` in milliseconds.
- Compares candidate commands against the baseline using Welch's t-test (`Faster`, `Slower`, `NoSignificantChange`).
- Supports terminal tables, `--markdown` (PR-ready), `--json`, and `--fail-on-regression` (exit code `2`).

## Build & Run

```bash
cargo test
cargo build --release
./target/release/benchdiff --warmup 2 --runs 10 "cmd_a" "cmd_b" --markdown
```
