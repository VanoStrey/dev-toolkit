# doccheck

Fast Markdown & repository broken-link and heading-anchor auditor for local dev and CI.

## Features

- Recursively scans `.md` and `.markdown` files (skipping `.git`, `node_modules`, `target`, `dist`, `build`, `.next`, `__pycache__`, `.venv`).
- Extracts local Markdown links outside fenced code blocks and inline code spans.
- Validates relative paths, repo-root `/path` links, `file://` URIs, and GitHub-style `#anchor` heading slugs.
- CI-ready `--json` output and `--strict` mode (exit code `2` when broken links or anchors are found).

## Build & Run

```bash
cargo test
cargo build --release
./target/release/doccheck /path/to/repo --strict
```
