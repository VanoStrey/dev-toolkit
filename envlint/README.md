# envlint

Fast `.env` drift, env-var reference, and secret leak auditor for local dev and CI.

## Features

- Parses `.env` and `.env.example` (supports `export KEY=VAL`, quotes, inline `#` comments, duplicate key detection).
- Recursively scans source files (`.rs`, `.ts`, `.tsx`, `.js`, `.py`, `.go`, `.sh`, `.yml`, `.toml`) for env-var references (`process.env.*`, `import.meta.env.*`, `std::env::var`, `os.getenv`, `os.environ`, `${VAR}`), skipping `target/`, `node_modules/`, `.git/`, `dist/`.
- Reports `missing_in_env`, `undocumented_in_example`, `unused_in_code`, `empty_in_env`, and `duplicate_keys`.
- Scans source files and `.env.example` for leaked secrets (known prefixes like `AKIA`, `ghp_`, `sk_live_`, `sk-proj-`, `xoxb-`, `AIza`, PEM private keys, and high-entropy sensitive assignments).
- CI-ready `--json` output and `--strict` mode (exit code `2` on critical issues or secret leaks).

## Build & Run

```bash
cargo test
cargo build --release
./target/release/envlint /path/to/repo --strict
```
