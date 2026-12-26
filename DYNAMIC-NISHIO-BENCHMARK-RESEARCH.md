# Research Report: One Puzzle, Ten Implementations — A Fixed-Trace Dynamic Nishio Performance Study

**Sudoku-Research · Experimental solver benchmarking · 26 December 2026**

This study measures a deliberately restricted, historically nonstandard search technique from the project's archived JavaScript solver. It is not a new technique registration, a migration into the Android Rust engine, or a claim that one language is universally faster than another. The goal is to make the *search workload* reproducible before comparing its implementations.

## 1. Principal findings

- The only permitted outer-loop operations are Dynamic Nishio eliminations and, **after all empty cells have exactly one remaining candidate**, Naked Single placements. On Platinum Blonde (#23), the original JS solver removes 197 of its 257 initial candidates, without placing any digit in the real grid, and subsequently fills all 60 empty cells.
- All ten implementations complete the same 257 ordered actions. Every action, per-action propagation-core invocation count, board and 81 candidate masks match the archived JS reference exactly. Each executes 45,312 propagation calls in aggregate, with a peak of 6,783 in a single Dynamic Nishio search. That is a count of **attempted propagation-core entries**, not internal inference steps.
- The independently checked solution is unique. All 197 eliminations and 60 placements agree with it. No explicit brute-force fallback, final-answer lookup in a finder, or unrelated technique search was permitted. The separate exact solver verifies results outside the timed workload; it is not part of the solving path.
- Three fresh-process sequential samples per non-JS implementation show C++ and C followed by Rust at the top of this specific test. The C++ and C builds use a shared C-compatible core, not two completely independent idiomatic implementations. Python also beats the original general-purpose JS oracle on this particular workload, a strong reminder that representation and framework overhead matter as much as language labels.

The experimental source, exact traces, reproduction instructions and raw measurements are in [assets/dynamic-nishio-benchmark](assets/dynamic-nishio-benchmark/README.md).

## 2. Historical calibration: why 6,790?

The fixed [legacy archive](https://github.com/Serpens-HBC672/Sudoku-Research/tree/1338524a448dc6d6a3b6d662061b262bb806572e) records how the maintainer and Claude originally calibrated the dynamic forcing-chain budget. The [actual source, lines 4424–4455](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4424-L4455), not just an explanatory report, defines `DFC_BUDGET = 6790`.

| Calibration stage | Calls |
| --- | ---: |
| Initial conservative guess | 4,000 |
| Temporary exploratory limit for Platinum Blonde | 40,000 |
| Recorded maximum for a successful Dynamic Nishio search | 6,783 |
| Final ceiling, rounded upward to the next multiple of ten | **6,790** |

The earlier [DevVer source from September 2026](https://github.com/Serpens-HBC672/Sudoku-Research/blob/d47a8f30e26b164d67901645460acb90124052c6/Sudoku%20v3.22.3%20-%20DevVer.html#L4422-L4453) preserves the same calibration. The present independent replay reproduces 6,783 at step 4, eliminating digit 3 from r1c3 with the initial grid still unchanged. The preceding eliminations are r1c1<>6, r1c1<>7 and r1c2<>9. This reproduces the recorded *numerical peak*; it does not assert that the original calibration's unrecorded search path was identical.

## 3. Fixed puzzle and reference solution

The [archived benchmark corpus, #23](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/%E6%B1%82%E8%A7%A3%E5%99%A8%E7%9A%84%E6%95%B0%E7%8B%AC%E5%9F%BA%E5%87%86%E6%B5%8B%E8%AF%95%E7%9B%98%E9%9D%A2%E5%8F%82%E8%80%83.txt#L581-L605) identifies Platinum Blonde (白金数独 / 白金金发) as attributed to Coloin (Colin Blackstone). It contains 21 clues. The previous full-registry JS record used 132 steps, with 10 Dynamic Nishio hits and a **project-specific** SE-style peak of 10.6. That score is not the standard SER itself.

```text
000000012
000000003
002300400
001800005
060070800
000009000
008500000
900040500
470006000
```

Unique solution (independently verified by MRV enumeration capped at two solutions; 114,200 recursive entries):

```text
839465712
146782953
752391486
391824675
564173829
287659341
628537194
913248567
475916238
```

The solution is supplied only for completed-action verification; it is never used to select a candidate, rank a branch, or terminate a finder. The input is the original board, not a pre-pruned hard state.

## 4. Search contract and storage

A fresh budget is allocated for every outer Dynamic Nishio finder. Candidate selection is row-major cell order, then ascending digit. Each candidate is assumed true; a proven contradiction yields exactly one real-grid elimination. The hypothetical board is not applied to the real board. In hypothetical propagation the first matching rule is applied, repeating until a contradiction, no further result, or the original 200-round guard.

The ordered dynamic rule list is precisely that in the [legacy code](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4371-L4422):

1. Naked Single
2. Hidden Single
3. Locked Candidates (pointing, then claiming)
4. Naked Pair
5. Hidden Pair
6. Naked Triple
7. Hidden Triple
8. X-Wing
9. Swordfish
10. One nested Nishio search with stable ascending candidate count, retaining row-major/digit order for ties. Its inner propagation is **only** Naked Single, Hidden Single, and Locked Candidates. It cannot recursively invoke itself.

The outer and nested calls share the 6,790 cap. A budget-exhausted branch is not treated as a contradiction. Both outer and nested enumeration order, exact candidate updates, unit-digit masks, contradiction conditions and first-match semantics are retained. The final fill phase runs only Naked Single. There is no invocation of the ordinary full-registry next-step or scan-all dispatcher; ALS, MSLS, AIC, Exocet, Dynamic Unary and Dynamic Multiple are not consulted.

### The two-bit-width questions

All versions use 9 **effective** candidate bits: digit `d` corresponds to `1 << (d-1)`, and the full mask is `0x1ff`. The real board and each hypothetical board have 81 cell values and 81 cell masks; unit/placed masks and incremental candidate changes are preserved. Ordinary arrays remain arrays or language-native indexed containers, not replaceable with a different logic model. The nine bits must agree, but a mask's storage width and a CPU register width are different matters.

| Implementation | Candidate-mask storage / representation |
| --- | --- |
| JavaScript | Number, bitwise operations converted to signed 32-bit integers; ordinary arrays, Sets/Maps and candidate-array wrappers in the archived implementation |
| AssemblyScript/WASM | Archived `StaticArray<u16>` mask storage, i32 WebAssembly arithmetic; no revised or experimental implementation |
| C/C++ and Rust | 32-bit unsigned masks; fixed scalar arrays; finite membership represented by indexed flags; conventional integer operations |
| C#, Java, Kotlin/JVM | 32-bit signed integer masks; arrays and native collections; fixed flag arrays or Sets consistent with logical membership |
| Go | uint32 masks, arrays/slices; deterministic finite membership and stable ordering |
| Python | Python integer values constrained to the nine logical mask bits, lists and ordered iteration; native `int.bit_count()` |

No implementation deliberately adds SIMD, extra search pruning, parallel search, heavier techniques, or a different branching heuristic. The published AS/WASM implementation was already historically optimized. The new isolated ports use language-native arrays/flags, in places precompute immutable cell/unit geometry, and omit unused UI/proof object construction and the legacy string conversion of true/false fact sets (Nishio only consumes the contradiction flag). These are genuine implementation differences. **Matching 45,312 calls does not mean matching every machine instruction, allocation, or intermediate object.** A strictly identical bit width, data layout and allocation schedule would constitute a different experiment; it would also penalize some runtimes artificially. We intentionally test the same ordered search semantics and do not claim to isolate bare language speed.

## 5. Runtime protocol

- Linux x86-64 cloud environment, reported processor AMD EPYC 9V74 80-Core Processor. The JS run was retained from the preceding test in the same cloud workspace, with the same reported processor model and Node version; a virtualized environment cannot prove identical physical core placement.
- One worker solves each board. No simultaneous benchmark runs. JVM process flags: `-XX:ActiveProcessorCount=1 -Xms128m -Xmx1g`; Go uses `GOMAXPROCS=1`; .NET receives `DOTNET_PROCESSOR_COUNT=1`. Runtime housekeeping/JIT threads are not prohibited. No affinity pinning, frequency lock or memory/energy measurement.
- Nine non-JS variants each ran three fresh processes in a deterministic shuffled order (seed 6790); initial concurrent correctness runs do not enter these samples. Timers cover the in-process solving loop and memory snapshots; trace serialization/verification and process startup are outside the timer. AS/WASM includes loading board and masks via the JS bridge and materializing the returned findings, but excludes module instantiation. Some variants include initial board construction while others prepare it just before the timer.
- The historical JS wall sample is **59.683740s**, including in-loop external result validation and JSON/JSONL trace I/O. Sum of JS finder calls plus Naked Single calls is **59.154705s**, excluding most outer-loop work. JS is explicitly **not rerun** per the maintainer's direction. Neither baseline is identical in timer boundaries to the newly timed variants; the two speedup columns expose that small boundary difference, but do not correct the larger representation/metadata difference.
- Native/JVM benchmarks may include JIT warm-up during solving. Three samples reveal limited run-to-run variance, not a rigorous confidence interval. All times are seconds, not milliseconds; build time is excluded.

| Implementation | Compiler/runtime |
| --- | --- |
| C++ | G++ 14.2.0, C++17, -O3 (shared C-compatible core) |
| C | GCC 14.2.0, C17, -O3 |
| Rust | rustc 1.101.0, -O, edition 2021 |
| Kotlin | Kotlin/JVM 2.2.21, target 21; OpenJDK 21.0.13.1 |
| Java | ECJ 3.43.0, target 21; OpenJDK 21.0.13.1 |
| WASM | AssemblyScript 0.27.31 (archived binary); Node v24.24.0 |
| Go | Go 1.25.5, GOAMD64=v1, GOMAXPROCS=1 |
| C# | .NET SDK 11.0.101, runtime 11.0.1, Release |
| Python | CPython 3.12.16; standard library only |
| JavaScript | Node v24.24.0, archived JS oracle (single historical sample) |

The embedded AssemblyScript module was extracted byte-for-byte from [the archived integrated WASM HTML](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/Sudoku%20v3.23.3-rc.3%20-%20WASM.html). SHA-256: `009d0805c461df9a49b7015b642fc9e8a6dd5f0503a957f4606639b39ccf6a1a`. The archive's [package manifest](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/package.json) pins AssemblyScript 0.27.31 with incremental runtime and optimize level 3. No new AS compiler result is mixed into results.

## 6. Results

Rank below is **measured implementation wall time inside the stated timer**, not an intrinsic ordering of languages. Samples are shown in measurement round order.

| Rank | Implementation | Samples (seconds) | Median / JS single sample (s) | JS wall / median | JS finder-time / median |
| ---: | --- | --- | ---: | ---: | ---: |
| 1 | C++ | 0.745 / 0.706 / 0.744 | 0.744 | 80.25× | 79.54× |
| 2 | C | 0.949 / 0.894 / 0.712 | 0.894 | 66.74× | 66.15× |
| 3 | Rust | 1.515 / 1.295 / 1.090 | 1.295 | 46.07× | 45.67× |
| 4 | Kotlin | 1.730 / 1.674 / 1.720 | 1.720 | 34.70× | 34.39× |
| 5 | Java | 1.941 / 1.817 / 1.659 | 1.817 | 32.85× | 32.56× |
| 6 | WASM | 2.148 / 2.274 / 2.018 | 2.148 | 27.79× | 27.54× |
| 7 | Go | 2.252 / 2.301 / 2.157 | 2.252 | 26.50× | 26.27× |
| 8 | C# | 6.893 / 6.254 / 5.899 | 6.254 | 9.54× | 9.46× |
| 9 | Python | 29.278 / 29.422 / 28.189 | 29.278 | 2.04× | 2.02× |
| 10 | JavaScript (prior single run) | 59.684 | 59.684 | 1.00× | — |

The median C++ sample corresponds to approximately 60,924 propagation entries per second; C to 50,671; Rust to 34,980; the existing WASM module to 21,098. These are counts of the same original search-core entries and therefore include many very cheap hypothetical states as well as very expensive ones. The counts should not be confused with ordinary top-level deductions per second.

The shared-source C and C++ results should not be exaggerated: their sample ranges overlap, and Rust's spread is comparatively wide. Kotlin and Java run on the same VM; their small difference is a measured difference between these specific implementations and trials, not proof of inherent JVM-language speed. Python's surprising result against the older JS implementation is not evidence that CPython is generally faster than V8. The JS path performs additional allocation and normalization, and Python's direct list/integer representation and built-in bit counting also differ. An investigation controlling all allocation/metadata paths and repeat counts would be needed to isolate individual causes.

## 7. Exact parity and research boundary

The [reference JSONL](assets/dynamic-nishio-benchmark/deferred.jsonl) records the board, all 81 masks before and after each of 257 actions, and the per-action budget count. A normalized TSV reference is also provided. SHA-256:
`c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`.

An independent MRV verifier establishes that the puzzle is uniquely solvable; an independent replay validates each accepted action against that solution, candidate mask and base constraints. The separate parity checker then compares every step of all 27 new measured trials with the JS reference. Thus equivalence is stronger than matching the final solved grid or the aggregate call count. This is a one-puzzle positive regression, not a general proof of the old propagation method's soundness or universal completeness.

| Result | All ten implementations |
| --- | ---: |
| Dynamic Nishio eliminations | 197 |
| Naked Single placements | 60 |
| Propagation-core calls | 45,312 |
| Maximum calls for a single finder invocation | 6,783 |
| Explicit fallback placements | 0 |
| Incorrect accepted removals or placements | 0 |
| Full trace step agreement | 257/257 |

The historical implementation is intentionally retained as a workload for a language study, not rehabilitated as a standardized human-solving technique. An elaborate hypothetical search compressed into a single deduction can produce a correct result, yet that does not make the designation or complexity rating faithful to human reasoning. The distinction discussed in the [earlier solver research report](SUDOKU-SOLVER-RESEARCH.md) remains in force. No current Android, JNI, lifecycle, native technique registry or scoring code changes were made.

The isolated experimental ports and verification were produced with OpenAI Dot-assisted development; the archived JS engine was built by the project maintainer with Claude, and the archived WASM implementation is preserved as shipped. The accompanying code discloses the practical implementation differences rather than attributing all observed acceleration to language choice.

## 8. Reproduction

See [build and execution commands, source files, exact trace, runtime metadata and raw samples](assets/dynamic-nishio-benchmark/README.md). The root project does not build these research programs, and releases are not triggered by this experiment. No executable files, SDK archives, private datasets or signing material are committed.

## 9. Follow-up experiment: how fast can pure JavaScript go?

**26 December 2026 · JS-only optimization extension.** The original table in Section 6 is intentionally unchanged. The maintainer asked whether the old JS implementation was fundamentally slow, or whether the same restricted search could compete once the historical interface and representation overhead were removed. The other nine implementations were not changed or rerun.

The new pure JavaScript engine achieves a median **193.281 ms** across seven fresh Node processes and **131.391 ms** in ten successive solves after one discarded in-process warm-up. Relative to the historical JS wall sample of 59.684 seconds, this is **308.79×** and **454.24×**, respectively. Every measured run still executes all 197 Dynamic Nishio removals, followed by 60 Naked Single placements, with 45,312 propagation calls and the exact 6,783 peak. Every run matches all 257 canonical TSV rows byte-for-byte; no trace replay, answer use, precomputed candidate decisions, native addon, WASM, or change in the search budget is allowed.

This is an observed performance envelope on one fixed test, **not a mathematical lower bound** on JS performance. A hypothetical lower bound would depend on processor, runtime, engine state and optimization rules.

### 9.1 What the historic interface was doing

The archive already maintains bitmaps for each cell, each unit/digit and placed digits (source [L4153–4246](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4153-L4246)). But the propagation-local `getCands` accessor [L4254–4261](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4254-L4261) reconstructs a fresh array of digits and does not attach the `.mask` field that [`candMaskAt` L6613–6619](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L6613-L6619) would read directly. Thus hot-path reads often convert mask → candidate array → mask. Even after this round-trip is removed, substantial ordinary-array allocation, cloning, Set/Map membership, sorted touched sets, intermediate objects and proof/fact packaging remain.

The maintainer recalls starting the project as a small web toy (fill, show answer, import) and only moving urgently toward bit operations once the solver had grown beyond roughly 30 techniques. This is a recollection of development, not an inference that Claude failed to optimize all prior versions. The archived source itself records a previous substantial reduction in propagation cost.

Two local patches tested the suspected interface issue without changing any registered deduction function or the original archive. Both use the same archived VM loader approach, with in-memory trace snapshots and output after the timer. The older original sample had in-loop logging/validation, so these one-off measurements are approximate comparisons.

| Variant | Change | Seconds | Exact trace |
| --- | --- | ---: | --- |
| Archived historical JS | Original timing | 59.684 | 257/257 |
| arrayMask | Add only `.mask` to returned hypothetical candidate arrays | 58.264 | 257/257 |
| directMask | Direct `.maskAt` return path; base cache stores masks rather than candidate arrays | 55.570 | 257/257 |

The modest improvement means the conversion defect was real but **not sufficient to explain the entire 60-second cost**. It would be misleading to attribute the later hundreds-fold acceleration to that one line. The larger gain comes from reengineering the restricted search path.

### 9.2 The compact pure-JS engine

Unlike the general-purpose historic UI-facing solver, the standalone engine can discard interfaces and proof output that the performance study never consumes. It uses ordinary ECMAScript and standard Node.js without invoking compiled WebAssembly or another language. The following optimizations preserve the search rules, first-match ordering, call counts and candidate state, while deliberately reducing computational work *within* a propagation call:

- Uint8 grid/geometry arrays and Uint16 digit masks (9 effective bits); 27×9 unit-digit position masks plus placed-digit masks. In the packed variants all core state is in a contiguous typed buffer, with 16-bit grid storage there.
- Precomputed cell/unit/position/peer geometry, popcount and first-set-bit lookups for all 512 possible 9-bit masks. Lexicographic pairs and triples are precomputed over all possible eligible position masks. These tables contain no puzzle answers, outcomes, or decision traces.
- Reusable root, outer and inner working states. Hypothetical branches clone the already-consistent masks/position tables using TypedArray.set, then apply the assumption and reset only local fact history. This avoids reconstructing the geometry and candidates in every nested call. Two propagation workspaces suffice because the historical nesting is limited to one level.
- Hidden Singles, locked candidates, hidden subsets and fish inspect the maintained unit-digit position masks directly instead of generating temporary arrays to rediscover those positions. Rules return status codes or update the selected action in place. UI and unconsumed string-set/proof metadata are not emitted.
- One variant maintains fixed 32-bit bitsets for the first available Naked/Hidden Single, with ascending index lookup reproducing original first-match order. Confinement-class tables recognize box rows/columns and line segments without repeated set construction. Nested MRV is stable cardinality buckets (cell/digit order inside a bucket), matching the archived sort.
- Monotone empty-cell/unit exhaustion is tracked when masks change and checked only after a selected action, rather than repeatedly materializing and sorting touched-object sets. The placed-digit masks are set before removing a filled cell's positions, avoiding transient false unit-exhaustion states. The transition-only variant updates single indexes only when a unit position mask moves to one position or zero.
- Fixed-capacity candidate workspaces, compact truth/false masks, no growing heap objects in the inner propagation loop, and no search parallelism. Snapshots and formatting are still retained for verification before/after the solve, but not constructed as UI findings in the hot path.

The derived masks are equivalent for the tested sequence, and the complete outer trace/call parity provides a strong fixed-workload test. This experiment does not assert universal internal substep parity or general soundness outside the tested states; the original solver's technique-definition caveats still apply.

A diagnostic V8 sampling profile of the unindexed compact variant (10 solves; profiler overhead excluded from the final timing comparison) attributed approximately 25.05% of sampled time to hidden-single scanning, 24.46% to locked-candidate scanning, 13.92% to hypothetical placement, and 10.12% to nested candidate enumeration. This motivated indexed singles, confinement classification and bucketing. After those changes, the hottest sampled functions shifted to incremental updates and locked-candidate scans. Profiles are observational, not controlled causal attribution.

### 9.3 Six compact implementations: fresh-process results

Same reported AMD EPYC 9V74 cloud CPU model, Node v24.24.0, single solver worker. Seven fresh-process runs per variant, one at a time in seeded shuffled order. Timers exclude one-time geometry table creation, V8 module startup, TSV serialization and reference lookup, but include the complete solve loop and in-memory trace copies. All 42 runs were accepted only after byte-for-byte comparison with the canonical JS trace.

| Variant | Distinct optimization | Seven solve samples (ms, round order) | Median (ms) | Min–max (ms) |
| --- | --- | --- | ---: | ---: |
| `optimized` | Direct typed masks + reusable branch workspaces | 314.9 / 425.6 / 369.2 / 354.7 / 349.4 / 276.6 / 282.4 | 349.435 | 276.583–425.620 |
| `optimized-indexed` | Add incremental naked/hidden-single bitsets | 368.2 / 281.3 / 245.0 / 251.4 / 191.5 / 216.0 / 201.1 | 244.955 | 191.526–368.220 |
| `optimized-packed` | Base variant with packed branch-state copying | 496.9 / 362.1 / 345.4 / 409.2 / 288.9 / 277.0 / 298.1 | 345.428 | 276.957–496.884 |
| `optimized-lookups` | Indexed singles + confinement lookup + MRV buckets | 255.2 / 260.6 / 264.6 / 245.5 / 163.4 / 159.0 / 158.7 | 245.541 | 158.733–264.636 |
| `optimized-final` | Lookups + packed state/indexes + transition-only updates | 243.8 / 221.3 / 265.3 / 193.0 / 197.7 / 152.6 / 152.5 | 197.725 | 152.488–265.343 |
| `optimized-transition` | Lookups + transition-only index updates, separate state arrays | 263.9 / 246.4 / 193.3 / 254.7 / 140.6 / 151.0 / 154.1 | 193.281 | 140.603–263.889 |

The `optimized-transition` variant achieved the best fresh-process median in this sample. The packed-state alternatives are useful negative results: more compact data placement did not automatically yield the fastest runtime in this V8 implementation. Single-run differences and the relatively wide cold ranges reinforce that a virtualized machine and optimizing JIT do not guarantee fixed runtimes.

### 9.4 Warm repeats and observed practical limit

In separate runs of the three most aggressive variants, one full solve was discarded for warm-up and ten full solves were measured in the same process, resetting all puzzle state and budgets each time. The geometry tables are constant, and no puzzle-specific outcomes are reused. The warm state is a separate protocol, not a replacement for the fresh-process table.

| Variant | Warm median (ms, 10 samples) | Min–max (ms) |
| --- | ---: | ---: |
| `optimized-lookups` | 135.676 | 128.579–153.426 |
| `optimized-transition` | 131.391 | 119.465–148.129 |
| `optimized-final` | 133.404 | 124.411–167.579 |

A reasonable **observed** envelope for this optimized JS workload in the tested environment is roughly **0.12–0.20 seconds** for the better variants (median differs between warm and fresh-process modes). The fastest warm sample of the winning variant was 119.465 ms, but its median, 131.391 ms, is a more useful characterization. Using the old JS cumulative finder-time sample (59.155 s) instead of wall time would still give approximately 306.06× fresh and 450.22× warm; neither is a perfectly controlled pure-language speedup comparison.

The fresh JS median is lower than every previously published implementation time in Section 6, including the then-fastest C++ build (~0.744 s). This is **not** evidence that JS is inherently faster than Rust or C++. The JS-only optimization extension deliberately uses additional representation and per-call improvements (unit-position indexing, direct bitset access, lookup tables, branch-state bulk copies, reusable state) that the other ports did not necessarily implement. Search trace parity is maintained, but equal high-level search paths are not equal executed machine operations. If the same optimizations were ported to the other languages, their relative positions could change again. No such retest was performed.

### 9.5 Reproducibility

The [experiment directory](assets/dynamic-nishio-benchmark/experiments/) contains the local legacy-variant loader, the compact baseline, [the winning optimized JavaScript source](assets/dynamic-nishio-benchmark/experiments/optimized-transition.mjs), patch files for four intermediate variants, a hash-checking derivation script, fresh and warm timing data, and summarized diagnostic profiles. All solver inputs are the original board, and the canonical trace is loaded only for output comparison, never for deciding any solver step.

From `assets/dynamic-nishio-benchmark` (see Section 8 for the archived download helper):

```sh
python3 experiments/derive-variants.py
node experiments/optimized-transition.mjs 1
node experiments/optimized-transition.mjs 11
python3 experiments/measure-optimized.py
# Optional: reproduce the slower, isolated archive patches:
python3 prepare-legacy.py
node experiments/legacy-variants.mjs arrayMask
node experiments/legacy-variants.mjs directMask
```

All variants emit a canonical trace with SHA-256 `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`. The new appendix and independent research scripts do not modify the historical archive, existing ten-language benchmark samples, Android app, JNI bridge, Rust solver or any registered technique. The results are a reminder that a benchmark measures actual code, not a language's reputation.

## 10. Additional mainstream runtimes and the shell-language challenge

**26 December 2026 · Extension of the original fixed-trace benchmark.** The maintainer asked whether other widely used languages, including shell languages, can run this deliberately expensive logic workload. This section extends the initial language comparison rather than modifying either Section 6's historical results or the aggressive JS-only optimization in Section 9.

We added standalone Swift, PHP, Ruby, Lua and PowerShell programs. Lua was tested with both the reference PUC Lua interpreter and LuaJIT; this is one language with two runtime implementations, not two distinct programming languages. GNU Bash was also implemented as a bounded experiment. These ports follow the baseline search contract, not the highly optimized JS-only lookups/indexed state of Section 9. Native array representation and library primitives differ and are disclosed. SQL is a specialized query language, TypeScript normally emits JavaScript, and hand-written assembly requires a specific ISA/ABI; none is silently counted as an independently measured entrant.

### 10.1 Full-board results

All six additional completed runtime entries reproduce the canonical **257/257 ordered actions**, including the exact 197 Dynamic Nishio removals followed by 60 Naked Singles, 45,312 propagation calls, peak 6,783, final grid and all 81 candidate masks at every step. SHA-256 of every normalized full trace is the same `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`. No answer lookup, external solving helper, unrestricted backtracking, additional techniques, or puzzle-specific lookup cache participates in search.

The host reports Linux x86-64 on AMD EPYC 9V74, consistent with the earlier experiments; same cloud computer class, not proof of pinned physical-core identity. All new full measurements are sequential and use a single solver worker. Swift was measured in three fresh processes; the slower additional runtimes have one sequential sample to keep the extension bounded. They are illustrative timings, not estimates of variance. The partial shell trials are separately labeled concurrent correctness diagnostics and excluded from the full-run ranking. No earlier language benchmark was rerun.

| Additional implementation | Samples | Sample(s), seconds | Median / single sample (s) | Timer |
| --- | ---: | --- | ---: | --- |
| Swift | 3 | 2.060 / 1.619 / 1.569 | 1.619 | monotonic in-process solve timer |
| LuaJIT | 1 | 18.834 | 18.834 | external wall; CPU 18.735s |
| PHP | 1 | 21.863 | 21.863 | monotonic in-process solve timer |
| Lua | 1 | 38.352 | 38.352 | external wall; CPU 38.235s |
| Ruby | 1 | 64.809 | 64.809 | monotonic in-process solve timer |
| PowerShell | 1 | 133.574 | 133.574 | stopwatch including trace flushes |
| GNU Bash | 0 complete | >120 s (bounded attempt) | — | no completed full solve |

PUC Lua and LuaJIT expose process CPU time via `os.clock()`; external wall time is provided here so the figures can be read in seconds alongside other implementations. It includes process startup and final trace writing. Internal CPU time is also preserved. PowerShell's Stopwatch measurement enables per-action trace flushing (needed for the capped diagnostic), so it includes output overhead. Swift/PHP/Ruby store in-memory traces and serialize outside the core timer. These small timer differences and implementation differences are not controlled away. PHP and Ruby are their ordinary CLI/interpreted configurations, not the most aggressively tuned available modes.

The Swift median falls between the previously measured Rust and Kotlin/JVM medians in Section 6. LuaJIT's externally measured wall time is roughly 2.04× lower than PUC Lua on this syntax-adapted port. PHP and LuaJIT are ahead of the earlier CPython sample in this specific workload, and PUC Lua and Ruby are slower than it. Ruby's single sample is slightly slower than the historical unoptimized JS sample. These placements do not compare against the extreme JS-only engine as if the same internal optimizations had been applied.

### 10.2 Versions and candidate representations

| Runtime | Version, configuration | Candidate-mask representation |
| --- | --- | --- |
| Swift | Swift 6.2.3 release for Ubuntu 24.04, x86_64-unknown-linux-gnu, exercised on Debian 13; `swiftc -O` | UInt32 masks / ordinary Swift arrays |
| Lua | official PUC Lua 5.4.8, built with `make linux` | Native signed 64-bit Lua integers, ordinary tables |
| LuaJIT | 2.1.1795877850, source commit `b82d612fe6d4d9901e63cb9fb9d7ddd201b03180` | 32-bit `bit.*` operators, ordinary tables |
| PHP | 8.4.28 CLI NTS, Debian 13 packages, default OPcache CLI disabled / no JIT | Signed native 64-bit integers, arrays |
| Ruby | MRI 3.3.14, Debian 13 packages, `--disable-gems`, YJIT not present, JIT not enabled | Tagged Integer representation, arrays and Hash-backed sets |
| PowerShell | PowerShell Core 7.5.4, official Linux x64 package | Int32 masks, PowerShell language classes, arrays and .NET builtin collections/bit operations |
| GNU Bash | GNU Bash 5.2.37(1)-release, x86_64 Linux | Native signed 64-bit shell arithmetic, indexed shell arrays |

Exactly nine bits are meaningful for candidate digits in all instances. A native integer or tagged numeric representation is not the same as the number of logical digits. LuaJIT uses a generated syntax adapter for the same Lua program (bit library calls, integer-floor conversion and equivalent table copying). Trace parity verifies that the adaptation did not change this workload. No compiled native numerical addon was used to offload a shell or interpreted port.

### 10.3 The PowerShell challenge: a real full solve

The first, concurrent correctness trial was stopped by an internal 120-second limit:

- elapsed: **120.013550 s**;
- 10 completed Dynamic Nishio eliminations; zero outer fills;
- 30,969 propagation entries in completed searches, peak 6,783;
- 3,103 entries already entered in the eleventh unfinished search;
- all ten emitted rows agree exactly with the corresponding canonical prefix.

That was not a solve. A later fresh-process, uncontended trial increased the cap to 300 seconds; it completed in **133.574215 seconds** and preserved the full canonical trace. It crosses the threshold from a bounded partial observation to a valid complete measurement. The PowerShell solver itself is written as PowerShell classes and functions and uses the platform's standard arrays, collections and bit operations; it contains no custom C# `Add-Type` program, P/Invoke, or external numerical solver. It can therefore be described as a genuine shell-language implementation. The runtime itself is implemented on .NET; that does not make the user program C#.

### 10.4 The GNU Bash challenge: bounded non-completion, not a fictional ranking

GNU Bash also supports integer arithmetic, bit operators, indexed arrays and functions. A pure Bash port was constructed with the original first-match rules, propagation cap and nested MRV order; the timed core invokes no external executable, no Python/awk program, and no compiled solver. The external `timeout` utility only bounds the trial.

The initial original-board trial reached **1,485 propagation entries in the first search at a 120-second timeout (exit 124)**, before completing even the first elimination. The reference first action requires 1,528 entries. Thus the observed count is an in-flight work counter, not a verified action and not an indication of the complete solve's time. A subsequent action-application arithmetic syntax defect, which the first run never reached, was corrected during the following diagnostic. The corrected final source has syntax validation and seeded-state evidence; an original-board completed run has not been verified. We deliberately do not extrapolate a complete solve time from 1,485 entries: branch sizes and rule work per propagation entry are highly nonuniform.

To establish that the Bash code was not merely counting iterations, we then independently supplied **the exact candidate state after step 193** from the canonical trace and let the corrected Bash program search/infer all remaining steps itself. It computed four further Dynamic Nishio removals and all sixty Naked Single placements: **64/64 ordered suffix rows matched** the canonical reference, including 241 propagation entries (peak 61), full board/masks and the unique final answer. Elapsed wall time was 22.659445 seconds. The seeded input is a diagnostic state, not the original puzzle and not a full-board timing. It reads no later action when solving; its output is compared separately.

Therefore the defensible conclusion is: Bash is expressive enough to implement the rules, and the same algorithm has verified late-state behavior, but the original-board Bash trial is unfinished and cannot be assigned a real full-completion ranking. This is precisely why shells are useful as orchestration tools rather than the typical choice for repeated CPU-intensive numerical search. The PowerShell completion, by contrast, has a measured complete time.

### 10.5 Reproduction and evidence

The additional standalone sources, runtime descriptions, exact partial/suffix evidence and sequential samples are in [the extra benchmark directory](assets/dynamic-nishio-benchmark/extra/). The original ten-way table and JS optimization results were preserved. Build/install the identified language runtimes separately; no toolchains, binaries or private data are committed. The archived canonical trace remains the only comparison output and is never read by the full-board solver to decide a step.

From `assets/dynamic-nishio-benchmark/extra`:

```sh
swiftc -O swift/main.swift -o swift/nishio-swift
python3 measure-extra.py
# Full or bounded shell challenge (run independently; do not time concurrently):
pwsh -NoLogo -NoProfile -File powershell/benchmark.ps1 -LimitSeconds 300 -Trace ps-full.tsv
timeout --signal=TERM --kill-after=5s 120s bash bash/nishio.sh > bash-limited.tsv 2> bash-limited.log
# Seeded suffix diagnostic, intentionally NOT an original-board benchmark:
bash bash/nishio.sh --seed-after 193 ../canonical.tsv > bash-seed.tsv
python3 verify-trace.py --offset 193 bash-seed.tsv
python3 verify-trace.py ps-full.tsv
```

The Bash timeout command is expected to return status 124 under the documented bounded conditions (the code may be faster or slower in a different environment); keep its progress log. LuaJIT's source can be regenerated via `python3 lua/make_luajit.py`. The portable measurement harness assumes compiler/runtimes on PATH. The actual tests used locally installed official SDK/package distributions. None of the additions changes any production native technique, Android code, JNI, release configuration or existing benchmark history.

Research and standalone language ports were prepared with OpenAI Dot assistance. The purpose is to test the workload, not to mock a language or declare a universal winner.

## 11. Native finals: C, C++, Rust, and genuinely handwritten x86-64 Assembly

**26 December 2026 · Open-optimization competition with a fixed search contract.** The maintainer asked the three native-language contestants and a handwritten assembly contestant to use their best practical implementation techniques. This follows the earlier conservative ports and the aggressive JavaScript-only extension. The other language measurements and the optimized JS results in earlier sections remain untouched; we do not erase them or recategorize the existing Android solver.

### 11.1 Rules and validation

The same original 21-clue Platinum Blonde puzzle, nine candidate bits, exact technique sequence, row-major/ascending-digit enumeration, first-match semantics, stable MRV nested order, 200-round propagation guard, and shared 6,790-call per-finder ceiling are mandatory. The outer loop first removes 197 candidates with Dynamic Nishio and only then fills the 60 Naked Singles. All four finalists complete 257 actions, 45,312 propagation-core entries, and a peak of 6,783. No unrelated solver technique, brute fallback, solution lookup, actual branch-result memoization, precomputed puzzle-dependent result or replay of the oracle is used. Precomputation of puzzle-independent geometry, bit-mask classifications and combination tables is permitted. Each entrant uses one solving worker.

Data layouts, register and memory widths, generated instruction selection, SIMD eligibility scans, incremental indexes, branch copying, compilation flags, inlining and other performance optimizations are open. Different operations within a propagation call are intentionally encouraged as long as they preserve the defined search semantics. Thus the competition is between four **optimized implementations** of the same search contract, not an experiment that isolates a language's inherent speed. The initial benchmark's simpler C/C++ shared implementation and the new independently optimized C++ implementation are distinct.

Full cold-process output is checked against the archive's byte-identical canonical TSV for every timed solve. Aggregate call, placement, elimination and peak counts are checked for every warm solve, with an entire canonical trace checked from the designated first or final solve of each repeated-process block (depending on entrant). The unchanged reference SHA-256 is `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`. This is a fixed-workload correctness study, not a proof of universal logical equivalence on all Sudoku grids.

### 11.2 What the finalists actually do

The new compact variants take the JS experiment's principal lesson: derived unit/position masks can be retained and copied into the next hypothetical branch, instead of re-scanning the board and constructing candidate-object lists repeatedly. Each entry is separately authored and has its own layout choices:

| Contestant | Selected final design |
| --- | --- |
| C | Compact incrementally maintained board; first-single bitsets; precomputed geometry, confinement and subset tables; stable MRV buckets; explicit AVX-512 confinement scans, vector 16-bit VPOPCNTW for subset/MRV eligibility, BMI2 PEXT unit projections, scalar POPCNT/TZCNT; build selects all three SIMD paths and a 512-bit vector preference. |
| C++ | Independent C++20 implementation using compact copied derived state, indexed singleton masks, compile-time/static versus dynamic paths, actual candidate-position masks for peer updates, const geometry, explicit AVX-512BITALG word popcount and shared pair/triple eligibility maps, BMI2 PEXT, masked confinement prefilter. |
| Rust | Compact u16 masks, geometric bound-justified unchecked indexing in release mode, cached immutable ordered combinations, first-single indexes, selective peer updates, stable MRV buckets, direct branch clone, explicit AVX512BW lane confinement, AVX512BITALG 16-bit VPOPCNTW and BMI2 PEXT, native optimized LTO code. |
| Handwritten x86-64 ASM | **1,342 lines of manually authored GAS Intel-syntax assembly** implementing all solving logic: initialization of the solve, outer Dynamic Nishio, inner/outer propagation, all nine base subrules, nested stable MRV, candidate changes, contradiction checks, and final Naked Singles. Reuses branch-derived state, incremental singleton index and monotone exhaustion transitions. Explicit AVX-512F 16-lane 32-bit confinement prefilter, BMI/POPCNT/TZCNT, unrolled three-unit position updates. |

The assembly contestant's 59-line C wrapper only prepares immutable geometry tables, calls the assembly solver, takes timestamps, checks post-run summary/answer/canaries and prints results. It does **not** solve any step. The independently assembled final object has undefined references only to geometric data symbols (`cells`, `ids`, `pos`, combinations and confinement/target/outside tables); no C/C++ solver callback. The assembly is not a compiler's generated `.s` listing relabeled as handwritten. All actual solver paths are written in assembly and form a distinct entrant.

In C's final `NO_FACT_HISTORY` variant, removing redundant fact history is confined to the specified finder contract: a fill selects a currently unfilled cell with a present candidate, and removals target only current unfilled candidates; all repeated removals are idempotent and all placements clear peer candidates. Within these invariants the explicit old true/false fact-history sets provide only an extra guard against malformed actions not produced by these finders. The remaining incremental masks and contradiction checks retain their semantics. It is not a license to remove that protection if other techniques or stale-action interfaces are introduced.

Disassembly was examined rather than assuming a CPU flag meant SIMD was used. The C/Rust/C++ binaries contain actual VPOPCNTW, mask tests, PEXT, TZCNT and bit-clearing operations. The handwritten assembly contains its explicit `vptestmd/vptestnmd` ZMM confinement operations and scalar POPCNT/TZCNT/BMI instructions. See the [instruction audit](assets/dynamic-nishio-benchmark/finals/evidence/instruction-audit.json); counts are static disassembled instruction occurrences, not dynamic instruction-retirement measures.

### 11.3 Diagnostic safety checks

- Optimized C and C++ each passed separate AddressSanitizer + UndefinedBehaviorSanitizer diagnostic builds and produced the exact canonical trace (leak checking disabled in the restricted runtime; no absence of all future bugs is implied).
- Rust's checked-index diagnostic build passed exact parity. The fixed geometric bounds, nonzero-mask bit-scan conditions, and index ranges justify the release's unchecked access; direct mask-classification and eligibility truth tables over 0..511 and PEXT projection tests were also exercised.
- Handwritten assembly's separate ABI-probe run checked SysV callee-saved GPRs, stack pointer preservation, and stack/workspace/action/control/result guard canaries. Its full canonical trace passed. The ABI probe is disabled in final timed runs. The wrapper's result guard and verification still operate outside the solve timer. Handwritten assembly does not receive ordinary C compiler sanitizer instrumentation; the canary/ABI checks establish the narrower stated guarantee.

See [source and diagnostic hashes](assets/dynamic-nishio-benchmark/finals/evidence/source-and-diagnostic-hashes.json). We make no claim of general unsafe-code proof or full arbitrary-input conformance.

### 11.4 Matched measurement protocol

- Same reported AMD EPYC 9V74 cloud CPU model, Linux x86-64; AVX-512F/BW/VL/BITALG, BMI1/2, POPCNT visible to the process. All official trials were pinned to available logical CPU 3 using `taskset -c 3`, serially, with one solver worker. The virtual machine can still vary physical scheduling, clocks and cache contention; no frequency lock, energy or memory benchmark is asserted.
- 21 fresh-process rounds with four contestants in seed-6790 shuffled order (84 complete solve trials). The timer is the contestant's in-process solve timer including trace snapshots, not process startup or trace file serialization; some initialization boundaries differ slightly as described. All 84 traces verified byte-for-byte, with identical per-step call counts.
- Three repeated-process blocks per entrant, each with 31 solves of a freshly reset board; discard the first sample in each block and retain the remaining 90 samples. Immutable geometry may already be available; no branch outcomes are cached across iterations. Every run's counts and each block's designated complete trace are checked. As above, some native implementations include initial-board setup inside the stopwatch; all snapshot formatting and external output is outside the timer.
- Build variants were independently explored during preparation, including PGO and alternative vector widths. The published finalists use **no PGO**; their final build commands are given below. Exploratory concurrent runs, sanitizer runs and a short reproduction smoke test are excluded from these official scores.

| Compiler / language | Final release build flags |
| --- | --- |
| C, GCC 14.2.0 | `-O3 -march=native -mprefer-vector-width=512 -flto -std=c17 -DLOCK_SIMD -DSUBSET_SIMD -DNESTED_SIMD -DNO_FACT_HISTORY` |
| C++, G++ 14.2.0 | `-std=c++20 -O3 -march=znver4 -flto -DNDEBUG` |
| Rust, rustc 1.101.0 | `--edition 2021 -O -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort` |
| Handwritten ASM | GNU as 2.44 via GCC 14.2.0, `-O2 -Wall -Wextra -no-pie` for assembly and the C wrapper. The handwritten core is not generated by GCC optimization. |

### 11.5 Results — C wins the measured finals

Times are in **milliseconds**. Median ranks use the fresh-process timing. Per-round first place refers to the fastest in-process solving time of those four matched sequential trials.

| Rank | Contestant | Fresh median (ms, 21 runs) | Fresh min–max (ms) | Warm median (ms, 90 retained runs) | Warm min–max (ms) | Fresh rounds won |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | C | 25.350 | 22.859–33.487 | 26.444 | 23.082–33.027 | 19/21 |
| 2 | Rust | 29.321 | 26.655–38.470 | 29.946 | 25.427–52.059 | 1/21 |
| 3 | C++ | 31.316 | 27.828–41.211 | 30.564 | 26.744–44.723 | 1/21 |
| 4 | ASM | 45.373 | 40.193–65.561 | 45.279 | 40.166–59.255 | 0/21 |

C's lead is not just a single lucky minimum: it won 19 of the 21 complete rounds and had the best median in all three warm blocks. Rust and C++ are close, with overlapping ranges and a less convincing difference; the exact ordering of those two is not universal. The best actual fresh C sample was 22.859 ms. All finalists are much faster than their baseline or previous archive comparisons under the different implementation protocol.

| Warm block | C (ms) | Rust (ms) | C++ (ms) | ASM (ms) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 26.754 | 30.179 | 30.281 | 45.707 |
| 2 | 26.357 | 33.088 | 34.539 | 45.783 |
| 3 | 25.647 | 28.550 | 28.204 | 44.029 |

At the C fresh median, the workload runs at roughly 1,787,489 propagation-core entries per second. It is about 35.3× faster than the original C port median from Section 6. The optimized Rust and independently authored C++ entrants are approximately 44.2× and 23.7× faster than their original baseline port medians. Those earlier comparisons are contextual only; implementations, timer details, affinity and environment scheduling were not identical. The previous extreme JS cold median was 193.281 ms, compared with 25.350 ms here; JS was not rerun or optimized again in this native competition.

The manually authored ASM path also substantially improved during development when derived state copying, incremental singleton indexes and explicit AVX-512 confinement checks replaced slower reconstruction/scalar scans. It ultimately takes 45.373 ms median in the fresh final trial. However, the fact that its programmer specified instructions directly does not make it faster than C/Rust/C++ by definition. It still has different state representation, vector width (16 dword versus other finalists' 32 word lanes), branch structure and handwritten register-allocation choices. Modern optimizers exploit those details, and all four binaries are executed as native machine instructions. We do not claim that any specific one of those factors alone caused the measured rank without a dedicated ablation.

**The champion of this four-implementation challenge is C.** That does not establish a universal "fastest language" title. It establishes a clear result under this fixed Sudoku workload, the four selected implementations and the stated measurement protocol. The large gains obtained in both JS and native code reinforce the same conclusion: high-level design, representation, search scope and implementation choices must be measured, not inferred from a language label.

### 11.6 Reproduction

The [native finals directory](assets/dynamic-nishio-benchmark/finals/) contains the four final sources (including the genuinely handwritten [assembly core](assets/dynamic-nishio-benchmark/finals/ports/asm/core.S)), the [timing runner](assets/dynamic-nishio-benchmark/finals/measure-native.py), [all raw fresh and repeated-process measurements](assets/dynamic-nishio-benchmark/finals/evidence/native-timings.json), verification and diagnostic evidence. No SDK, executable, profile database, private tool or generated assembly dump is included. Build from `assets/dynamic-nishio-benchmark/finals` on an x86-64 CPU exposing the specified instruction features:

```sh
gcc -O3 -march=native -mprefer-vector-width=512 -flto -std=c17 -Wall -Wextra -Wpedantic -DLOCK_SIMD -DSUBSET_SIMD -DNESTED_SIMD -DNO_FACT_HISTORY ports/c/nishio.c -o ports/c/nishio
g++ -std=c++20 -O3 -march=znver4 -flto -DNDEBUG ports/cpp/nishio.cpp -o ports/cpp/nishio-cpp
rustc --edition 2021 -O -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort ports/rust/optimized.rs -o ports/rust/nishio-rust
gcc -O2 -Wall -Wextra -no-pie ports/asm/wrapper.c ports/asm/core.S -o ports/asm/nishio-asm
python3 measure-native.py --cpu 3
# ABI/guard diagnostic, outside final timing:
ports/asm/nishio-asm 1 --abi-probe --trace > asm-diagnostic.tsv
python3 verify.py asm-diagnostic.tsv
```

On a different CPU, select an available logical CPU for `--cpu` and do not run the explicitly AVX-512-targeted builds on hardware without those instruction extensions. These are isolated, architecture-specific research executables, not new production Android compatibility requirements. On the fixed benchmark all four preserve the canonical sequence; the Android, Rust production engine, JNI, release workflows and historical artifacts remain unchanged.
