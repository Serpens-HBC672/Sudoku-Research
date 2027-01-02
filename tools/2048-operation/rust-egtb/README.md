# Rust/WASM EGTB AIPlayer search

This is a **hybrid**, compatible port of the AIPlayer search used by the
`egtb` option of the phase-one Operation 65536+ HTML at SR commit
`490b57df095631647f8d0c94ffa7a4dbc6355830`.

The original C++/Emscripten WASM remains **the unchanged endgame-table
database and probe engine**, as well as the original four-bit table movement
interface. We replace its AIPlayer's recursive search with Rust/WASM,
retaining the existing JS scheduler, table validation, deterministic logical
clock, engine handoff, and UI. The Rust player handles only the original
four-bit rank domain: the existing five-bit heuristic handoff must be
preserved for ranks above 32768.

## Provenance and licensing

The original page explicitly names upstream
[game-difficulty/2048EndgameTablebase](https://github.com/game-difficulty/2048EndgameTablebase)
commit `02a13cfd15d381a97c0b2de2020ceb6a0fbe4309`. At that commit,
`docs/ai_core.wasm` SHA-256 is
`ab830751630f1bb1744087772942861d5379ea467fd930023530c91326c18140`,
identical to the embedded binary. Its last rebuild is commit
`6fba8fb9be3962b23aee54af4a5096ce137c5a9b` (2026-10-06, “Rebuild WASM for bounded merge-goal search depth”).
There is no diff in the relevant search/movement source between the rebuild
and the page-pinned commit. Port inputs:

- `native_core/src/AIPlayer - wasm.cpp`, `native_core/include/AIPlayer - wasm.h`
- `native_core/include/{BoardMover,CommonMover,MergeDepthPolicy}.h`
- `native_core/src/bindings_wasm.cpp` for the exposed AIPlayer properties.

The port is GPL-3.0-only; the original copyright and credit apply, see the
adjacent `../LICENSE-GPL-3.0` and the upstream license. It is not a new
trained model and does not reimplement or replace the published table data.

## Exact semantics and extreme-optimization choices

- Original 64-bit nibble board, 65,536 row entries, four direction order
  left/right/up/down, strict greater-than tie handling, chance order 4 then 2.
- Paired horizontal row lookups: one packed 64-bit entry holds both XOR
  deltas and left-score; derive two directions together and transpose once
  for vertical movement. The original non-merging rank-15 behavior remains.
- Paired 16-bit signed evaluation values are stored with bias 8192 in a
  packed 32-bit word. The four row sums use one packed integer addition
  stream; bounded values cannot carry between lanes. The startup check
  exhausts all row values to check lane bounds. Dynamic bonus patches are
  represented using the same bias.
- Leaf evaluator reuses the transposed vertical results rather than
  transposing them again for both axes, while corner penalties still
  evaluate the real board.
- SWAR byte comparison for sparse goal-mass extraction; only matching
  nibbles are visited with trailing-zero / lowest-set-bit deletion.
- 64-byte aligned 8-way transposition buckets, original 32-bit signature,
  6-bit depth / effort and 20-bit score packing. WASM SIMD128 inspects
  all signatures in four vector loads, identifies zero entries via lane
  masks, and horizontally reduces minimum replacement effort. Preserves the
  original lookup order, deepest matching entry update, **last empty /
  first minimum-effort tie** policy, and score/depth packing semantics.
- No per-node heap allocations, no atomics in the single-threaded browser
  search, old cache storage is reused between player constructions; every
  search still clears the same active bucket domain before lookup.
- The original 1,048,576-node clock check cadence and deadline init, root
  extra node counts, spawn weights 58983/6553, pruning, dynamic mask,
  merge-depth goal, repeated search and exact score arithmetic remain.
  The synchronous imported `env.clock_ms` is connected to the same
  `operationWasmClock`; JS's original 25 logical-ms-per-poll rule is not
  modified. Wall-clock timing mode is still wall-clock timing mode.
- Release opt-level 3, fat LTO, one codegen unit, panic abort, SIMD128.

The scope is the actual VM-facing AIPlayer configuration: default spawn
rate 0.1, merge urgency 0, merge-depth protection enabled. The webpage
does not use the upstream EvilGen or arbitrary custom training parameters.
Rust module state is singleton per dedicated browser worker, matching
the page's single AIPlayer. Its additional cache memory is ~32 MiB while
the original WASM table memory is still present. This is not a claim
that every possible board across all browser engines has been exhaustively
verified.

## Build and integrate

Rust 1.101.0 (`4fe83d837`, 2026-12-22); no external dependencies.

```sh
rustup target add wasm32-unknown-unknown
./build.sh
```

Exact optimized binary used for the benchmark: 42,954 bytes; SHA-256
`dd83dc3945c356c5be8967fe34be9869d78b8c84e9afc7c040711638d53375d7`.
Without SIMD128, scalar fallback code exists in the source, but it was
not the published benchmark build.

Include `adapter.js` in the EGTB worker and pass the Rust WASM bytes on the
worker's init message. Then initialize:

```js
ai_core = await installRustEgtb(await createAICore({wasmBinary:d.wasm}), d.rust);
```

The adapter replaces `AIPlayer` and forwards `find_best_egtb_move` and
`move_board` unchanged to the original C++ module. Direct ABI:

- `egtb_init(i64 board)`, `egtb_board(i64 board)`: unsigned bitboard bits
  are passed as JS BigInt, not Number.
- `egtb_prune(i32)`, `egtb_do_check(i32)`, `egtb_stop(i32)`, `egtb_clear()`
- `egtb_start(i32 depth,i32 timeout_ms)`
- `egtb_best()`, `egtb_score(i32 0..3)`, `egtb_nodes()` (i64/BigInt),
  `egtb_stopped()`, `egtb_dead()`, `egtb_evaluate(i64 board)`,
  `egtb_move(i64 board,i32 direction1..4)`.

Use valid, playable rank-domain boards; the original C++ reads an invalid
score-array index when no best direction exists, whereas Rust guards
that case.

## Verification and preliminary matched benchmark

```sh
# Run before replacing the page, or set OP_EGTB_BASELINE_HTML to the pinned
# phase-one source. Existing worker source is extracted from that file.
OP_EGTB_BASELINE_HTML=/path/to/phase-one.html node verify.cjs
# Optional OP_EGTB_RUST_WASM and comma-separated OP_EGTB_FIXTURES.
```

The verifier runs the actual Worker, same scheduler and original table WASM,
alternating order of the two implementations per fixture. For every attempt
within each move it asserts exact depth, original timeout, stop flag, score
array, direction, reported node count, and logical ticks. It also asserts
the chosen move, source and final depth. **22/22 fixtures passed**, including
3 table-source hits, the 7 original matched fixtures and 12 fixed-LCG
generated positions. The unedited raw timing summary is in
`BENCHMARK.jsonl`. Node.js v24.24.0, AMD EPYC 9V74 cloud CPU, matched
single pass. This is not a strength-rate test or a universal device-speed
claim.

| Board | Source | Original C++/WASM ms | Rust search hybrid ms | Speedup |
|---|---|---:|---:|---:|
| 1000000000000001 | search (cold) | 65.33 | 82.75 | 0.79× |
| 1234000010000010 | search | 4.03 | 2.06 | 1.96× |
| 0000234501262367 | search | 400.16 | 268.52 | 1.49× |
| f000123402343456 | search | 7.21 | 4.29 | 1.68× |
| fedcba9876541100 | search, depth 14 | 10035.30 | 7949.54 | 1.26× |
| fedcba0098765432 | search, depth 12 | 9943.89 | 7570.56 | 1.31× |
| eeddcba987654300 | search, depth 11 | 5667.64 | 4361.94 | 1.30× |
| 112010056abc0def | L3 | 85.91 | 87.35 | 0.98× |
| 522400407abc0def | L3 | 135.50 | 106.07 | 1.28× |
| 486280428abc0def | L3 | 45.59 | 40.32 | 1.13× |
| **All 22 total** | matched | **26901.65** | **20853.19** | **1.29×** |

The optimized hybrid wins by 29% throughput in this matched run (22.5%
less wall time). The already highly optimized upstream C++ is not “crushed”
on every board; cold start and one table validation were marginally slower.
No reduced depth, node budget, changed move, or omitted table validation is
used to obtain this result. A longer seed sweep and independent hardware
measurements remain future validation.
