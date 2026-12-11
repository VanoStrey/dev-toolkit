#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

RUST_TOOLS=(loglens envlint doccheck benchdiff bountyfind httpcheck schemaprobe)

for tool in "${RUST_TOOLS[@]}"; do
  echo "==> [$tool] cargo test + release build"
  (cd "$ROOT_DIR/$tool" && cargo test && cargo build --release)
done

echo "==> [polyrhythm] npm test + build"
(cd "$ROOT_DIR/polyrhythm" && npm test && npm run build)

echo "==> [doccheck] self-check all Markdown links in workspace"
"$ROOT_DIR/doccheck/target/release/doccheck" "$ROOT_DIR" --strict

echo "All checks passed."
