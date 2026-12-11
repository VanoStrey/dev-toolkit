# httpcheck

Fast HTTP/API health-checker with status code, JSON-path, body substring, and latency SLA assertions for local services and CI.

## Features

- Checks one or more URLs via CLI flags or batch-checks a JSON array of endpoint specs (`--file checks.json`).
- Asserts HTTP status (`--status`), latency SLA (`--max-ms`), body substring (`--contains`), and nested JSON field equality (`--json-path`, `--json-eq`).
- CI-ready `--json` output and exit code `2` when any endpoint check fails.

## Build & Run

```bash
cargo test
cargo build --release
./target/release/httpcheck --status 200 --max-ms 1000 --json-path current_user_url https://api.github.com
```
