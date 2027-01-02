# Upstream-style deterministic adaptive depth

The previous fixed-node policy remains the default and is not changed. In the folded research settings the alternate `上游自适应深度（实验）` can be selected before a new seeded game. It applies only to the five-bit Rust/WASM heuristic search, including the high-rank handoff. TD and EGTB remain unchanged.

## Search contract

Reference: [nneonneo/2048-ai 41e298f, 2048.cpp](https://github.com/nneonneo/2048-ai/blob/41e298f4571a9505e421e3a19af7a1cb372a368c/2048.cpp). For each board, exclude empty cells when counting distinct ranks, set depth to `max(3, distinct - 2)`, and complete all legal root moves at that depth. The reference checks depth/probability at the chance-node entry, before spawning. The port follows that ordering, 90/10 spawn probabilities, probability threshold 0.0001, f32 score accumulation, and per-root generation resets. The direct-mapped full-key cache is bounded instead of the C++ unordered map, so cache eviction can change results. This is an upstream-style experimental policy, not a claim of bit-identical chess strength.

No elapsed-time cutoff selects a move. If the u32 node counter would overflow, the search rejects rather than accepting a partial move. A background worker is required for the browser entry to avoid freezing the page. The displayed fixed-node budget is ignored in this mode. The five-bit board supports true 32768+32768 and 65536+65536 merges. For root states with two 32768s or rank 16+ the terminal-value handling distinguishes negative valid evaluations from true death, because the original four-bit evaluation domain was never designed for those boards.

## Verification

9 ordinary rank-0..14 fixture directions and depths were checked against unmodified C++ search at the pinned commit. All match; values may differ slightly due to the bounded table. Three high-rank fixtures check legal moves and deterministic repetition. Repeated seed-42 100-step adaptive trajectories match. Baseline node-budget 100-step trace remains e2bf99770ef429dedc9ee7726c05d3cb789206455aaa63043900cefba3735546. The 32 MiB EGTB payload is preserved and the existing 500-probe test remains passing.

```sh
node tools/2048-operation/test-adaptive.cjs
node tools/2048-operation/benchmark-trajectory.cjs
node tools/2048-operation/egtb-extension/test-extension.cjs
node tools/2048-operation/test-adaptive-browser.cjs
```

No complete-game success-rate claim has been established. Compare frozen policies over the same independent seeds before launching a large sweep.
