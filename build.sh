#!/usr/bin/env bash
set -e
cargo build --target wasm32-unknown-unknown --release --target-dir ./target
WASM="./target/wasm32-unknown-unknown/release/phayang.wasm"
B64=$(base64 < "$WASM" | tr -d '\n')
printf 'window.WASM_B64 = "%s";\n' "$B64" > wasm_bundle.js
echo "Built wasm_bundle.js ($(wc -c < wasm_bundle.js) bytes)"
