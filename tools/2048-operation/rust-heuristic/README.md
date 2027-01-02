# Deterministic 5-bit Expectimax: Rust/WASM

This is a deterministic, exact-search-semantics port of the browser `AI2048Kit` fixed-node-budget path. The original JavaScript algorithm remains a parity oracle; the legacy wall-clock-budget path is outside this port's interface.

## Build and verify

Rust/Cargo 1.101.0 was used. No external Rust crates are needed. The standard scalar WASM target is intentional: an experimental `+simd128` auto-vectorized build did not deliver a consistent improvement on the common corpus.

```sh
rustup target add wasm32-unknown-unknown
cargo test --release
cargo build --release --lib --target wasm32-unknown-unknown
node differential.cjs
cargo run --release --bin bench
```

Artifact: `target/wasm32-unknown-unknown/release/operation_heuristic.wasm` (32,371 bytes; SHA-256 `0df4a115afb260f76c92f5b499ec4479ad82c12671f2409cbfd6fe0f7b8f4e06`). Profile: opt-level 3, fat LTO, one codegen unit, panic abort. No fast-math, reassociation, randomness, or real-clock cutoffs.

## Raw WASM ABI

- `init() -> i32`: build tables and initialize the engine, returns 1.
- `search(r0:u32,r1:u32,r2:u32,r3:u32,node_budget:u32) -> i32`: deterministic research search. The rows retain the existing JS five-bit layout (leftmost low five bits). Returns 0 up, 1 down, 2 left, 3 right, -1 no move, -2 invalid board or zero budget.
- `result_depth(), result_nodes(), result_tt_hits(), result_forced() -> u32`. Forced is 1 if only one legal direction was available.
- `result_value() -> f64`: exact baseline evaluation.

Independent single instance per browser worker is expected. Calls are synchronous. No shared memory and no JS imports are necessary. Rank inputs are restricted to 0..17, which covers all intended game states. The total rank mass even under hypothetical 24-ply future spawns bounds intermediate ranks well below 31; unchecked array accesses are safe under that invariant.

## Exact optimizations retained

The board is four 20-bit rows. SWAR-style pair interleaving transposes the rows and columns instead of looping over all sixteen cells. All 1,048,576 row movements, f32 heuristic values, and four-bit empty masks are precomputed. The cache is compact: each 40-bit board half shares a u64 tag with the generation or remaining depth; each complete entry is 24 bytes. The original hash, 18-bit direct mapping, tie-order, generation wrap clearing, and permissive deeper-cache substitution are preserved. The recursive path allocates nothing. Remaining-depth/cache behavior exactly matches the legacy approximation (the port does not claim perfect optimal play).

An important accelerated path fuses the pair of spawned leaf evaluations: six of the eight row/column heuristic values do not change. Sixteen const-generic row/column specializations substitute only two table values, maintaining the original floating-point addition order. The leaf-only subtree accounts for precisely the original number of budgeted max-node visits; when the budget would abort, the discarded incomplete score is never needlessly evaluated. Cached results are not changed. The prior completed iteration remains the result on an incomplete iteration.

Variants measuring separate cache arrays, positive SIMD128 auto-vectorization, a branchless five-bit SWAR occupancy-mask compression, and propagating transposed boards between chance and max levels were tried and were not consistently faster than the selected scalar fused-leaf implementation.

## Provenance

The matching semantics are the project's existing JS implementation; this derivative is GPL-3.0-only consistently with the encompassing 2048-operation page. The original nneonneo heuristic provenance remains in that page. The 32-entry power constants use exact JS values recorded as round-trip f64 decimal literals, so heuristic f32 rounding agrees with the baseline rather than relying on different host libm implementations.

Detailed benchmark: [BENCHMARK.md](BENCHMARK.md).
