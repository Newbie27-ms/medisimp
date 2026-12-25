#!/bin/sh
# Compiles src/lib.rs for the browser demo. Run it after every change to src/lib.rs.
set -e
cd "$(dirname "$0")"
rustup target add wasm32-unknown-unknown
cargo rustc --lib --release --target wasm32-unknown-unknown --crate-type cdylib
cp target/wasm32-unknown-unknown/release/medisimp.wasm docs/medisimp.wasm
chmod 644 docs/medisimp.wasm
echo "Updated docs/medisimp.wasm"
