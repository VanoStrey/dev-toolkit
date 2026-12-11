# loglens

Fast streaming JSONL / NDJSON and plain-text log triage CLI in Rust.

## Features

- **Streaming analysis:** reads files or piped `stdin` (`-`) line by line with minimal memory overhead.
- **Schema auto-detection:** extracts `level`/`severity`/`lvl`, `timestamp`/`ts`/`@timestamp`, `message`/`msg`/`error`, `route`/`service`/`component`, and `duration_ms`/`latency_ms` from JSONL, with automatic plain-text fallback.
- **Error & warning clustering:** normalizes dynamic tokens (`<UUID>`, `<IP>`, `<HEX>`, `<NUM>`) to group recurring failures with counts and sample lines.
- **Latency percentiles:** computes `min`, `p50`, `p95`, `p99`, and `max` overall and per component/route.
- **CI-ready:** supports `--json` output and `--fail-on-error` (exits with code `2` when errors are present).

## Build & Test

```bash
cargo test
cargo build --release
```

## Usage

```bash
# Analyze a log file
./target/release/loglens app.jsonl

# Read from stdin, filter by level and substring
cat server.log | ./target/release/loglens - --level error,warn --grep timeout --top 5

# Machine-readable JSON output + CI gate
./target/release/loglens app.jsonl --json --fail-on-error
```
