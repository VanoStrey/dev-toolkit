# Dev & CI Toolkit

A suite of fast, zero-bloat Rust CLI utilities and an interactive Web Audio sequencer built collaboratively in this workspace.

## Tools

| Project | Stack | Purpose | Status |
| :--- | :--- | :--- | :--- |
| [loglens](loglens/README.md) | Rust (`serde`, `serde_json`) | Streaming JSONL & plain-text log triage, error clustering (`<UUID>`, `<IP>`, `<NUM>`), and latency percentiles (`min/p50/p95/p99/max`) | `cargo test` (12/12) + `--release` |
| [envlint](envlint/README.md) | Rust (`serde`, `serde_json`) | `.env` vs `.env.example` drift auditor, multi-language env-var reference scanner, and secret leak detector | `cargo test` (9/9) + `--release` |
| [doccheck](doccheck/README.md) | Rust (`serde`, `serde_json`) | Markdown & repository broken-link and `#anchor` heading-slug auditor | `cargo test` (6/6) + `--release` |
| [benchdiff](benchdiff/README.md) | Rust (`serde`, `serde_json`) | Shell command benchmarker & statistical A/B regression comparator (Welch's t-test, `--markdown`, `--json`) | `cargo test` (7/7) + `--release` |
| [bountyfind](bountyfind/README.md) | Rust (`serde`, `serde_json`, `curl`) | Live CLI scanner for open paid GitHub bounties and HackerNews contract opportunities | `cargo test` (6/6) + `--release` |
| [httpcheck](httpcheck/README.md) | Rust (`serde`, `serde_json`, `curl`) | HTTP/API health-checker with status, JSON-path, body, and latency SLA assertions for CI | `cargo test` (7/7) + `--release` |
| [polyrhythm](polyrhythm/package.json) | React 19 + TypeScript + Vite + Tailwind CSS v4 + Web Audio API | Euclidean polyrhythmic sequencer (`E(k, n)`) with 6 synthesized voices and concentric SVG visualizer | `npm test` (5/5) + `npm run build` |

## Quick Verification

```bash
./scripts/check_all.sh
```

## Install All 6 Rust CLIs

```bash
./scripts/install.sh            # installs to ~/.local/bin
PREFIX=/usr/local/bin ./scripts/install.sh
```

Or individually:
```bash
# Rust CLI tools
(cd loglens && cargo test && cargo build --release)
(cd envlint && cargo test && cargo build --release)
(cd doccheck && cargo test && cargo build --release)
(cd benchdiff && cargo test && cargo build --release)
(cd bountyfind && cargo test && cargo build --release)
(cd httpcheck && cargo test && cargo build --release)

# Web app
(cd polyrhythm && npm test && npm run build)
```

## Dogfooding Examples

```bash
# Audit all Markdown links in this repository
./doccheck/target/release/doccheck . --strict

# Audit env-var references across polyrhythm
./envlint/target/release/envlint ./polyrhythm

# Benchmark loglens vs envlint startup
./benchdiff/target/release/benchdiff --warmup 2 --runs 5 \
  "./loglens/target/release/loglens --help" \
  "./envlint/target/release/envlint --help"
```
