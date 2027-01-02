# Operation 65536+ seed sweep

This campaign uses the real embedded engines, not an approximation and not future RNG lookahead.

| Board phase | Engine |
|---|---|
| No 32768 | TD 8×6, 2-ply / critical 3-ply |
| Exactly one 32768 | Existing Rust/WASM EGTB, including 32 MiB tables and deterministic logical time |
| Two 32768 or any rank ≥16 | Five-bit Rust/WASM nneonneo-style adaptive depth, through true game-over |

The second 32768 triggers the final handoff **before** merging, because the two prior engines are four-bit. The browser's opt-in hybrid choice uses the same stage predicate and fixed adaptive policy; seed and parameters need the same published engine bytes (and pinned model). The browser may stop on an operational watchdog; it does not choose a different partial result. No selected lucky seed is covertly hard-coded.

## Persistent runs

One workflow, up to 20 matrix shards, each with a unique explicit seed list. Each Job further partitions its assigned seeds into 1–4 independent Node processes (default 4, limited by visible CPU count). No seed is duplicated across the two partition levels. Each process owns one verified model, its private exact-value cache and its independent checkpoint directory; the parent merges worker deltas before artifact upload. Default proposal: 200 seeds, 50 minutes/shard; actual sweep requires a request. The workflow does not launch a production sweep when code is pushed. Source updates instead run the real model smoke tests and publish the new hybrid browser entry.

Start a sweep by workflow dispatch if available, or change `request.json` **in this branch** (not main). Example request, intentionally not committed until a sweep is authorized:

```json
{"requestId":"sweep-001","count":200,"start":0,"end":4294967295,"shards":20,"processes":4,"budgetMinutes":50}
```

Change requestId on each subsequent invocation. The inclusive uint32 range is a ceiling; each invocation picks the first `count` unfinished seeds, skipping completed records, not starting over. Reserve disjoint ranges for collaborators. Large runs should be staged after pilot timing. All results are saved under `results/<campaign SHA-256>/`. The campaign fingerprint includes both Worker sources, WASM binaries, 32 MiB compressed payload, rule engine, TD model hash, harness and V8 version. Node 24.24.0 is pinned in Actions. A changed fingerprint will not silently continue a previous experiment.

Every completed game writes a compact JSONL record (score, final board, steps, max tile, phase counts, milestones, trace hash); successful 65536+ games also retain their complete move trace. In-progress games checkpoint directions, board, score, RNG draw count, stage information and trace hash every 256 moves, at handoff, and at graceful timeout. Resume reconstructs the exact RNG and board by replaying directions; no random values are passed to a solver. Engine failure does not count as a loss. A true terminal board, spawn mass and score identity are checked; zero partial games count as completed. Each shard uploads available delta and checkpoints before the 6-hour runner limit, followed by a single collector that verifies and merges by seed, rejects conflicting records and out-of-plan seeds, and pushes fast-forward.

Abrupt runner termination before artifact upload can lose that shard's unarchived progress; the previously committed ledger stays intact. An interrupted or failed collector retains available artifacts for recovery. This is not an independent backup against GitHub-wide outage.

## Local commands

```sh
cd tools/2048-operation
node sweep/run.cjs --identify
node sweep/test-resume.cjs /path/to/8x6patt.f32
node sweep/plan.cjs --start 0 --end 4999 --count 200 --shards 20 --out /tmp/plans
node sweep/parallel.cjs --model /path/to/8x6patt.f32 --plan /tmp/plans/0.json --out /tmp/shard0 --budget-seconds 3000 --processes 4
```

For local use, merge with `collect.cjs --artifacts <folder containing shard directories>`; the default base is the campaign directory. Resume tests use temporary ledgers only. The full model is the already published 512 MiB `8x6patt.f32` release; weights are not committed. No completed production seed or 65536 success is claimed by a smoke test.

## Exact TD hot-path optimization

Headless TD uses pre-generated bitmask expressions for the pinned eight patterns × eight symmetries, preserving the 64 float32 lookups and f64 addition order. A 65,536-slot exact-key direct cache uses separate u32 low/high board words, a validity byte and a float64 value (~1.06 MiB); collisions only replace entries. An allocation-free packed-move path bypasses redundant public validation and returns the two words directly; SWAR nibble equality counts rank-15 tiles without a loop. Native Node file reading and SHA-256 verification load the pinned model without a second 512 MiB copy. Browser TD remains the independent reference. The source optimizer is included in the campaign fingerprint. The EGTB and adaptive Rust/WASM kernels are byte unchanged.

`benchmark-td.cjs` checks all decision fields except elapsed time, and full TD prefixes of four seeds up to death/first 32768. `benchmark-parallel.cjs` tests the same four TD prefixes across 1/2/4 independent processes including model loading and interprocess overhead. `test-parallel.cjs` verifies disjoint partitions and real-model resume. These are benchmarks, not production sweep results.
