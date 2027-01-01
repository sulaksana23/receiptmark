#!/bin/sh
# Builds the playground's WebAssembly: ./web/build.sh, then serve the web folder.
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml --target-dir wasm/target
cp wasm/target/wasm32-unknown-unknown/release/receiptmark_web.wasm receiptmark.wasm
