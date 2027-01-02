# Heuristic Rust/WASM parity and performance

Environment: AMD EPYC 9V74 80-Core Processor; Node v24.24.0 / V8, Rust 1.101.0 (4fe83d837). Warm single-threaded kernel medians. Each paired JS/WASM position uses the same fixed 500,000 max-node cap, with five alternated warm runs in the **same Node process and V8 realm**. The native column uses the same Rust source and release flags, independently warmed over nine repetitions. These are not end-to-end browser frame latency or seed-sweep throughput. Cold one-off JS initialization 52.28 ms, WASM compilation+initialization 43.92 ms, native initialization 21.81 ms.

| Hex rank fixture | Direction | Depth | Nodes | JS ms | Rust/WASM ms | Speedup | Rust native ms |
|---|---|---:|---:|---:|---:|---:|---:|
| 1000000000000001 | up | 5 | 35,840 | 1.604 | 0.669 | 2.40x | 0.568 |
| 1234000010000010 | right | 6 | 243,442 | 6.929 | 2.675 | 2.59x | 2.326 |
| 0000234501262367 | left | 5 | 500,000 | 16.289 | 7.591 | 2.15x | 6.273 |
| f000123402343456 | right | 5 | 500,000 | 18.334 | 8.908 | 2.06x | 6.703 |
| fedcba9876541100 | left | 13 | 17,030 | 1.374 | 0.736 | 1.87x | 0.743 |
| fedcba0098765432 | up | 14 | 500,000 | 32.417 | 16.871 | 1.92x | 16.499 |
| eeddcba987654300 | left | 21 | 500,000 | 42.829 | 22.244 | 1.93x | 21.018 |

Sum of the seven per-position medians: JS 119.775 ms, Rust/WASM 59.693 ms (2.00x), native 54.131 ms. The fixed-node cap is not necessarily fully consumed; naturally resolved trees still stop exactly where baseline stops.

The earlier JS baseline was executed inside a VM context and was not a sound basis for language comparisons. The corrected same-realm direct-function baseline is 1.37–42.83 ms on these fixtures, not the previous 19–468 ms claim. The Rust/WASM optimization is a real roughly 2x gain over the corrected JS baseline, not a falsely inflated 10–20x win obtained with harness asymmetry.

## Validation

- Native unit tests: transpose round-trip, independent naive transpose, and 32768+32768 / 65536+65536 merges to ranks 16 and 17.
- All seven common fixtures at the fixed 500,000 cap: **exactly equal** direction, completed depth, node count (including aborted iteration), numeric f64 value, TT hits, and forced status.
- 28 edge/cap cases: empty board, forced/terminal board, high-rank inputs, checkerboard, six-rank mixed board at budgets 1/10/1,000/10,000.
- 900 sequential moves: seeds 42, 123, 4294967295, each 300 steps at 10,000 nodes. Independent existing seeded game mover; exact JS/WASM decision parity at each move. Combined trace SHA-256 `24238ab0e5c53d53e15de8c873a299de0a5fc76f86a5fa2a8814e9ec8c0ec425`.
- Native direct benchmark reported the same seven direction/depth/nodes/hits/values. Browser integration is separately verified by the parent integration test; these tests exercise the actual compiled WASM raw ABI. Full-game 65K/131K success rates are not established.

## Optimization selection

The first bitboard/cache port reached roughly 1.04–2.32x. Reusing the six unaffected heuristic values for leaf pairs, preserving exact summation, and specializing 16 cell paths improved the kernel materially. A branchless SWAR occupancy mask, structure-of-arrays cache, auto-vectorized SIMD128 build, and recursively carrying both board orientations remained candidates but were not selected because the aggregate measurements did not consistently improve the scalar leaf-fusion version. This is intentionally deterministic: no approximate values, altered cache sizes, different tie order, changed budgets, or additional pruning were used.
