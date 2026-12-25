#!/usr/bin/env bash
set -euo pipefail
target="${1:-}"
if [[ -z "$target" ]]; then echo "usage: $0 <rust-target>" >&2; exit 2; fi
cargo build --release --features gui --target "$target"
out="dist/$target"; rm -rf "$out"; mkdir -p "$out"
if [[ "$target" == *windows* ]]; then cp "target/$target/release/rnotepad-plus-plus.exe" "$out/"; else cp "target/$target/release/rnotepad-plus-plus" "$out/"; fi
cp README.md "$out/"
echo "Packaged $out"
