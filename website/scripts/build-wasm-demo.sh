#!/usr/bin/env bash
set -euo pipefail

# Build the per-component stories as a WebAssembly demo for the documentation site.
# Routes are selected at runtime with ?component=<slug> (default: button).
# Requires: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version 0.2.130 --locked

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

cargo build -p fluent-story --target wasm32-unknown-unknown --release
wasm-bindgen \
  --target web \
  --out-dir website/docs/public/demo \
  --out-name gallery \
  --no-typescript \
  target/wasm32-unknown-unknown/release/fluent-story.wasm

echo "WASM stories written to website/docs/public/demo"
