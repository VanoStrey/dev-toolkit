# schemaprobe

Infer clean TypeScript interfaces and Rust `serde` structs from messy JSON & JSONL samples.

## Features

- Merges schemas across JSONL lines or multiple files, automatically marking inconsistent/missing fields as optional (`?` in TS, `Option<T>` in Rust).
- Combines `Int` + `Float` into `number` / `f64`, handles `null` unions, and generates nested Rust structs with `#[serde(rename = "...")]` when needed.
- Reads from files or piped `stdin`.

## Build & Run

```bash
cargo test
cargo build --release
cat api_samples.jsonl | ./target/release/schemaprobe --rust --name ApiItem -
```
