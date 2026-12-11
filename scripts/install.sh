#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local/bin}"
TOOLS=(loglens envlint doccheck benchdiff bountyfind httpcheck schemaprobe)

mkdir -p "$PREFIX"

for tool in "${TOOLS[@]}"; do
  echo "==> Building $tool (release)"
  (cd "$ROOT_DIR/$tool" && cargo build --release --quiet)
  install -m 755 "$ROOT_DIR/$tool/target/release/$tool" "$PREFIX/$tool"
  echo "    Installed $PREFIX/$tool"
done

echo "Done. Make sure '$PREFIX' is in your PATH."
