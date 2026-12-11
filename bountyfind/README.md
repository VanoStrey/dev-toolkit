# bountyfind

Live CLI scanner for open paid GitHub bounties and freelance opportunities.

## Features

- **Live public APIs:** queries GitHub Search Issues (`is:issue is:open label:bounty`) and HackerNews Algolia API via system `curl`.
- **Reward extraction:** parses USD amounts (`$500`, `$1,250`, `300 USD`, `$2k`) from titles and issue bodies.
- **Filtering & ranking:** filter by `--lang`, `--min-usd`, `--max-comments`, `--source <github|hn|all>`, and sort by reward, recency, and lowest competition.
- **JSON output:** `--json` for scripting and automation.

## Build & Test

```bash
cargo test
cargo build --release
```

## Usage

```bash
# Find open bounties with >= $50 reward and <= 5 comments
./target/release/bountyfind --min-usd 50 --max-comments 5 --limit 10

# Filter by Rust language
./target/release/bountyfind --lang rust --limit 10

# Output JSON from both GitHub and HackerNews
./target/release/bountyfind --source all --json --limit 15
```
