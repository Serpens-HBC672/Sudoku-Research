# TD hot path and intra-Job parallelism

The deterministic search policy and original browser model stay unchanged. This optimization only specializes the headless 8×6 TD evaluator and runtime, and partitions independent seeds across processes. The two Rust/WASM binaries, EGTB table, RNG and handoff policy are unchanged.

## Implementation details

- Statically generated 64 tuple index expressions (eight patterns × eight symmetries). Group source nibbles with identical shifts, fuse masks, use direct typed-array loads, preserve original float32 table values and sequential float64 sum order. No reduced search depth or approximated weights.
- 65,536 exact-key slots using two u32 key words, f64 value, u8 validity (1,114,112 bytes; ~1.06 MiB). Hash collisions replace rather than alias. Cache values are pure for the immutable verified model.
- Direct packed movement through the existing precomputed row/column tables, avoiding repeated direction validation and per-move tuple allocation. SWAR rank-15 counting; skip impossible rank-16 checks inside the four-bit search when its target is 65536.
- Native Node file read and SHA-256 verification, then aligned Float32Array views; no re-encoding or second 512 MiB model buffer.
- 1–4 independent processes per matrix Job, each with its own explicit disjoint seed list and checkpoint files. Parent merges completed records and checkpoints; collector can recover child artifacts after a failed parent merge. Processes are limited by visible CPU count.

## Same-workload local measurements

AMD EPYC 9V74, Node 24.24.0, real pinned 512 MiB weights. 2,003 fixed board evaluations (including critical-depth and handoff fixtures) compared full result records except elapsed time. Candidate medians, ms:

| Candidate | ms |
|---|---:|
| Original | 363.50 |
| Static tuple indices | 109.71 |
| Exact cache only | 204.27 |
| Both | 84.19 |
| Both + packed movement / SWAR | 64.56 |
| Larger cache (2^18) without packed movement | 69.32 |
| Smaller cache (2^14) without packed movement | 90.39 |

Repeated boards can benefit from cache warmth; these are not whole-game speed guarantees. Fresh TD prefixes for seeds 42, 123, 456, 789 (through first 32768 or death), 58,561 steps total, exact direction, node, ply, evaluation, score and board trace for all variants:

| Candidate | seconds |
|---|---:|
| Original | 14.583 |
| Final 2^16 cache + packed movement | 3.305 |
| Same with 2^18 cache | 3.539 |
| Same with 2^17 cache | 3.372 |

Final TD compute-core speedup about 4.41× on this corpus. 2^16 chosen based on complete fresh-prefix measurement, not warm microbenchmark alone. The two 32768 cases stopped before EGTB; this is not a hybrid success-rate measurement.

`benchmark-td.cjs` reruns the original/final parity and measurements; `benchmark-parallel.cjs` measures actual headless execution including file loading and message passing. CI checks browser/headless prefix parity and four-process checkpoints. No production sweep is launched by verification.

Actual headless final engine across the same four TD prefixes (including model load, worker messages and game rules):

| Processes | Wall seconds | Sum of per-process maximum RSS |
|---|---:|---:|
| 1 | 6.780 | 770 MiB |
| 2 | 3.766 | 1,535 MiB |
| 4 | 2.943 | 3,043 MiB |

4-way throughput improved 2.30× against one process. All 58,561 moves, scores and terminal/transition boards match. RSS is an upper bound from summed individual peaks, not simultaneous system RSS; later EGTB phases have additional memory use. Local host has 9 visible CPUs; the GitHub-hosted 4-vCPU benchmark is also run by the verification workflow. Do not extrapolate into a 4× whole-sweep claim.
