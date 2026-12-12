#!/usr/bin/env bash
set -euo pipefail

# Build the gallery as a WebAssembly demo for the documentation site.
# Requires: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version 0.2.130 --locked

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

cargo build -p gallery --target wasm32-unknown-unknown --release
wasm-bindgen \
  --target web \
  --out-dir website/docs/public/demo \
  --out-name gallery \
  --no-typescript \
  target/wasm32-unknown-unknown/release/gallery.wasm

echo "WASM demo written to website/docs/public/demo"
