#!/usr/bin/env bash
# Build the WebAssembly package into js/dist/{node,web}.
# Requires: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version <the wasm-bindgen version in Cargo.lock>
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build -p mathparser-wasm --release --target wasm32-unknown-unknown
wasm="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/mathparser_wasm.wasm"

rm -rf js/dist
wasm-bindgen "$wasm" --target nodejs --out-dir js/dist/node
wasm-bindgen "$wasm" --target web --out-dir js/dist/web
# The generated per-target package.json/.gitignore files are not needed.
rm -f js/dist/*/package.json js/dist/*/.gitignore
# Refresh the copy used by the browser demo.
mkdir -p demo/wasm
cp js/dist/web/mathparser_wasm.js js/dist/web/mathparser_wasm_bg.wasm demo/wasm/
ls -l js/dist/node js/dist/web
