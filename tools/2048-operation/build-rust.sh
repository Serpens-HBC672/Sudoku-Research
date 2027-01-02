#!/usr/bin/env bash
# Rebuild the two source-pinned Rust WASM search modules and update the single-file page.
set -euo pipefail
cd "$(dirname "$0")"
(
  cd rust-heuristic
  RUSTFLAGS='' cargo build --locked --release --lib --target wasm32-unknown-unknown
  cp target/wasm32-unknown-unknown/release/operation_heuristic.wasm engine.wasm
)
(
  cd rust-egtb
  RUSTFLAGS='-C target-feature=+simd128' cargo build --locked --release --lib --target wasm32-unknown-unknown
  cp target/wasm32-unknown-unknown/release/operation_egtb.wasm engine.wasm
)
node embed-rust-heuristic.cjs rust-heuristic/engine.wasm
node embed-rust-egtb.cjs rust-egtb/engine.wasm
sha256sum rust-heuristic/engine.wasm rust-egtb/engine.wasm
