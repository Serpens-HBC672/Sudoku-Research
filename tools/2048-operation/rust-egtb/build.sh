#!/bin/sh
set -eu
cd "$(dirname "$0")"
export RUSTFLAGS="-C target-feature=+simd128"
cargo build --locked --release --target wasm32-unknown-unknown
sha256sum target/wasm32-unknown-unknown/release/operation_egtb.wasm
