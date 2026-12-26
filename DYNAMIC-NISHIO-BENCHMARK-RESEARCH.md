# Research Report: One Puzzle, Many Languages — A Fixed-Trace Dynamic Nishio Performance Study

**Sudoku-Research · 26 December 2026 · Single-worker experimental benchmark**

[Reproduction guide and sources](assets/dynamic-nishio-benchmark/README.md) · [Raw measurements](assets/dynamic-nishio-benchmark/results/) · [Canonical trace](assets/dynamic-nishio-benchmark/verification/canonical.tsv)

## 1. Unified leaderboard

The benchmark solves Platinum Blonde (#23) using only the archived Dynamic Nishio search and, at the end, Naked Singles. All completed implementations reproduce **197 eliminations, 60 placements, 45,312 propagation-core calls and a peak of 6,783 calls**. They match the same 257 ordered actions and candidate states. No explicit brute-force fallback is allowed.

**C wins the optimized native finals: 25.350 ms**, followed by Rust, C++ and handwritten x86-64 Assembly. Pure JavaScript improves from 59,683.740 ms in the archive to 193.281 ms in its fastest tested variant (131.391 ms warm). The result is a ranking of *measured implementations of this workload*, not a universal language-speed ranking.

The table contains 21 completed entries and one unfinished attempt. Each language appears at most twice: its original baseline and its best measured optimized variant, where applicable. Lua's two runtimes share one language; AS/WASM means the archived AssemblyScript module rather than handwritten assembly. Intermediate experiments remain in the raw results, not in the leaderboard.

All numeric timings below are **milliseconds**. Entries are sorted by median of fresh-process samples (or the sole sample when n=1). Parentheses contain minimum–maximum and retained sample count; warm samples are separate and do not determine ranks.

| Rank | Implementation / source | Compiler or runtime | Fresh median (range; samples) | Warm median (range; samples) |
| ---: | --- | --- | ---: | ---: |
| 1 | [C · optimized](assets/dynamic-nishio-benchmark/optimized/native/ports/c/nishio.c) | GCC 14.2.0 · C17 | **25.350** (22.859–33.487; n=21) | 26.444 (23.082–33.027; n=90) |
| 2 | [Rust · optimized](assets/dynamic-nishio-benchmark/optimized/native/ports/rust/optimized.rs) | rustc 1.101.0 · edition 2021 | **29.321** (26.655–38.470; n=21) | 29.946 (25.427–52.059; n=90) |
| 3 | [C++ · optimized](assets/dynamic-nishio-benchmark/optimized/native/ports/cpp/nishio.cpp) | G++ 14.2.0 | **31.316** (27.828–41.211; n=21) | 30.564 (26.744–44.723; n=90) |
| 4 | [x86-64 Assembly · optimized](assets/dynamic-nishio-benchmark/optimized/native/ports/asm/core.S) | GNU as 2.44 · x86-64 | **45.373** (40.193–65.561; n=21) | 45.279 (40.166–59.255; n=90) |
| 5 | [JavaScript · optimized](assets/dynamic-nishio-benchmark/optimized/javascript/optimized-transition.mjs) | Node 24.24.0 | **193.281** (140.603–263.889; n=7) | 131.391 (119.465–148.129; n=10) |
| 6 | [C++ · baseline](assets/dynamic-nishio-benchmark/baseline/ports/cpp/nishio.cpp) | G++ 14.2.0 | **743.745** (706.210–744.628; n=3) | — |
| 7 | [C · baseline](assets/dynamic-nishio-benchmark/baseline/ports/c/nishio.c) | GCC 14.2.0 · C17 | **894.243** (712.448–948.845; n=3) | — |
| 8 | [Rust · baseline](assets/dynamic-nishio-benchmark/baseline/ports/rust/main.rs) | rustc 1.101.0 · edition 2021 | **1,295.386** (1,090.078–1,515.261; n=3) | — |
| 9 | [Swift · baseline](assets/dynamic-nishio-benchmark/baseline/ports/swift/main.swift) | Swift 6.2.3 | **1,619.308** (1,569.141–2,060.017; n=3) | — |
| 10 | [Kotlin · baseline](assets/dynamic-nishio-benchmark/baseline/ports/kotlin/Nishio.kt) | Kotlin/JVM 2.2.21 · JDK 21 | **1,719.997** (1,674.298–1,729.867; n=3) | — |
| 11 | [Java · baseline](assets/dynamic-nishio-benchmark/baseline/ports/java/Nishio.java) | ECJ 3.43.0 · JDK 21 | **1,816.669** (1,659.018–1,941.207; n=3) | — |
| 12 | [AS/WASM · baseline](assets/dynamic-nishio-benchmark/baseline/ports/wasm/bench.mjs) | AssemblyScript 0.27.31 · Node 24.24 | **2,147.732** (2,017.930–2,273.677; n=3) | — |
| 13 | [Go · baseline](assets/dynamic-nishio-benchmark/baseline/ports/go/main.go) | Go 1.25.5 | **2,251.801** (2,156.632–2,300.729; n=3) | — |
| 14 | [C# · baseline](assets/dynamic-nishio-benchmark/baseline/ports/csharp/Program.cs) | .NET 11.0.1 · SDK 11.0.101 | **6,253.946** (5,899.283–6,893.163; n=3) | — |
| 15 | [Lua (LuaJIT) · baseline](assets/dynamic-nishio-benchmark/baseline/ports/lua/bench_luajit.lua) | LuaJIT 2.1.1795877850 | **18,833.573** (n=1) | — |
| 16 | [PHP · baseline](assets/dynamic-nishio-benchmark/baseline/ports/php/nishio.php) | PHP CLI 8.4.28 · JIT off | **21,863.329** (n=1) | — |
| 17 | [Python · baseline](assets/dynamic-nishio-benchmark/baseline/ports/python/bench.py) | CPython 3.12.16 | **29,278.299** (28,188.952–29,422.277; n=3) | — |
| 18 | [Lua (PUC) · baseline](assets/dynamic-nishio-benchmark/baseline/ports/lua/bench.lua) | PUC Lua 5.4.8 | **38,352.199** (n=1) | — |
| 19 | [JavaScript · baseline](assets/dynamic-nishio-benchmark/baseline/replay.mjs) | Node 24.24.0 | **59,683.740** (n=1) | — |
| 20 | [Ruby · baseline](assets/dynamic-nishio-benchmark/baseline/ports/ruby/nishio.rb) | MRI 3.3.14 · JIT off | **64,808.602** (n=1) | — |
| 21 | [PowerShell · baseline](assets/dynamic-nishio-benchmark/baseline/ports/powershell/benchmark.ps1) | PowerShell Core 7.5.4 | **133,574.215** (n=1) | — |
| — | [GNU Bash · incomplete](assets/dynamic-nishio-benchmark/baseline/ports/bash/nishio.sh) | Bash 5.2.37 | 120 s cap; no full result | — |

**Measurement boundaries:** initial baseline ports used three sequential fresh processes each; archived JS was a historical single wall-time sample including trace I/O and external solution validation. Lua and LuaJIT report external wall time (including startup and output), with their internal CPU times retained in [additional results](assets/dynamic-nishio-benchmark/results/additional/sequential-timings.json); PowerShell's Stopwatch includes trace flushing. All other fresh figures are in-process solve timers, including search and snapshots but excluding compilation, process startup and external trace serialization (minor initialization differences remain). Optimized JS and the native finals are separately measured campaigns; only the four native finalists have 21 pinned matched rounds. Thus cross-campaign ranks are descriptive rather than a fully controlled head-to-head significance test.

## 2. Fixed workload and historical calibration

The [archived benchmark corpus #23](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/%E6%B1%82%E8%A7%A3%E5%99%A8%E7%9A%84%E6%95%B0%E7%8B%AC%E5%9F%BA%E5%87%86%E6%B5%8B%E8%AF%95%E7%9B%98%E9%9D%A2%E5%8F%82%E8%80%83.txt#L581-L605) attributes Platinum Blonde (白金金发) to Coloin (Colin Blackstone). It contains 21 clues. The old full-registry JS record used 132 steps, ten Dynamic Nishio deductions and a project-specific SE-style maximum of 10.6, not a standardized SER score. This study deliberately restricts the allowed top-level rules.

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

Unique solution (MRV enumeration, capped at two solutions; 114,200 recursive entries):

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

The solution is used for independent verification, never for candidate choice, branch pruning or deciding when a finder succeeds. The timed search starts from the original board, not a pre-pruned hard state.

### 2.1 Why 6,790?

The maintainer and Claude initially set a conservative budget of 4,000. Platinum Blonde forced a temporary exploratory ceiling of 40,000; the historical successful finder maximum was 6,783, rounded upward to 6,790. The [actual archived source](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4424-L4455) and [September DevVer](https://github.com/Serpens-HBC672/Sudoku-Research/blob/d47a8f30e26b164d67901645460acb90124052c6/Sudoku%20v3.22.3%20-%20DevVer.html#L4422-L4453) preserve that calibration. This benchmark reproduces the numerical peak at step 4, eliminating r1c3<>3 after r1c1<>6, r1c1<>7 and r1c2<>9. It does not prove that the historical calibration used the same unrecovered search path.

### 2.2 The exact search contract

Outer elimination considers candidates row-major, ascending digit; assume each candidate true and return the first contradiction as one real-grid elimination. Only when every remaining empty cell has a singleton mask does the real-grid fill phase begin. Inside a hypothetical state the first matching rule is applied; then restart from the first rule. The [archived dynamic rule order](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4371-L4422) is:

1. Naked Single → Hidden Single → Locked Candidates (pointing, then claiming).
2. Naked Pair → Hidden Pair → Naked Triple → Hidden Triple.
3. X-Wing → Swordfish.
4. One nested Nishio search: stable ascending candidate count, cell/digit order for ties. Inner propagation uses **only** Naked Single, Hidden Single and Locked Candidates. No recursive nested search beyond this level.

The outer and inner calls share one 6,790-entry budget per finder; each propagation has the original 200-round guard. Budget exhaustion is not a contradiction. No ALS, AIC, MSLS, Exocet, Dynamic Unary or Dynamic Multiple, ordinary registry dispatch, alternative branch heuristic, unrestricted search, or cached puzzle-dependent decision is permitted. The 45,312 count is attempted propagation-core entries, not internal inference steps.

All representations use nine meaningful candidate bits (`0x1ff`, digit d → `1 << (d-1)`). Storage width, CPU register width, memory layout, allocation and precomputation of puzzle-independent geometry are implementation choices. Equal search calls do not imply equal allocations or executed instructions. This distinction is the basis for the open-optimization experiments.

## 3. Performance engineering: where the time went

### 3.1 Legacy JavaScript: bitmaps without a fully bitmap-native interface

The archive already maintained per-cell, unit/digit and placed-digit bitmaps ([source L4153–4246](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4153-L4246)). Masks were ordinary JS Numbers, converted to signed 32-bit operands by bitwise operators. The propagation-local [getCands accessor, L4254–4261](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4254-L4261) rebuilt a digit array but did not attach the `.mask` field used by [candMaskAt, L6613–6619](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L6613-L6619). A hot-path read could therefore perform mask → array → mask. The underlying data were bitsets, but the interface still incurred array, iterator, membership and proof-object overhead.

The maintainership history explains the debt: this began as a tiny front-end puzzle tool, and bitwise optimization became urgent after technique count exceeded roughly thirty. The archive documents earlier meaningful performance work; this is not a claim that the original implementation had never been optimized.

Two isolated archive patches tested the interface hypothesis: adding `.mask` measured 58.264 s; bypassing the array through a direct accessor and storing masks in the base cache measured 55.570 s. Each was one exact-trace sample with snapshots in memory; the original wall sample included additional logging. Improving only that layer was insufficient. [Patch samples](assets/dynamic-nishio-benchmark/results/javascript/legacy-patch-samples.json) and [loader](assets/dynamic-nishio-benchmark/optimized/javascript/legacy-variants.mjs) preserve the experiment.

### 3.2 Winning pure JavaScript: data-oriented state and transition indexes

The optimized engines replace generic UI-facing objects with compact typed state, while maintaining the same first matching output. This repo retains all six tested JS variants, including intermediate variants recreated by patches, and the final winning source:

- **Compact representation.** Uint8Array for grid/geometry, Uint16Array for nine-bit candidate masks; 27×9 unit-digit position masks plus placed-digit masks. Maintain these incrementally when placing/removing a candidate rather than rebuilding candidates on each read.
- **Lookup tables.** All 512 possible digit/position masks have precomputed popcount, first-bit and confinement classification. Lexicographically ordered pairs/triples are precomputed over eligible position sets. Immutable cell/unit/position/peer geometry is shared. These are bounded mathematical tables, not stored results for Platinum Blonde.
- **Cheap hypothetical branching.** Allocate reusable root, outer and inner working states once; clone *derived* position state with TypedArray.set rather than rescan the board on entry. Only two hypothetical workspaces are needed because there is one nested layer. Clear local fact history and apply the assumption.
- **Indexed first-match rules.** Maintain 32-bit bitsets for available Naked/Hidden Singles. Hidden subsets, locked candidates and fish consume unit-digit positions directly. Confinement tables replace temporary set construction; stable cardinality buckets replace sorted candidate objects in nested MRV.
- **Transition-only bookkeeping.** Update a hidden-single index only when its position mask transitions into or out of a singleton (including zero). Track monotone cell/house exhaustion at mutation time, inspect it after the selected action, rather than assembling and sorting touched-object sets. On placement, set placed-digit masks before clearing the cell's candidate positions so a satisfied house is not transiently marked exhausted.
- **Allocation discipline.** Fixed-size workspaces, compact truth/false masks, directly written action records, no unused proof strings or UI finding objects in the inner loop. Snapshot copies remain within the solve timer for trace verification.

A diagnostic V8 sampling profile of the unindexed compact variant found ~25.05% of sampled time in Hidden Single scanning, 24.46% in locked candidates, 13.92% in placement and 10.12% in nested enumeration. Indexing and bucketing addressed these hotspots; the profile is observational, not a controlled causal ablation.

Seven fresh runs for each of six variants yielded the best median for [optimized-transition.mjs](assets/dynamic-nishio-benchmark/optimized/javascript/optimized-transition.mjs). The packed-state alternatives did not automatically win: the closest had a 197.725 ms median versus 193.281 ms, with overlapping ranges. The ten retained warm samples of the winner had a 131.391 ms median. Against the 59,683.740 ms historical wall sample, these are approximately **309× fresh and 454× warm** (the legacy finder-only time was 59,154.705 ms). Neither is an exactly matched timer comparison or a theoretical JavaScript speed limit. The current JS engine is pure ECMAScript, no native addon or WASM.

[All 42 fresh samples](assets/dynamic-nishio-benchmark/results/javascript/optimized-timings.json) · [Warm samples](assets/dynamic-nishio-benchmark/results/javascript/warm-timings.json) · [Profiles](assets/dynamic-nishio-benchmark/results/javascript/profile-summary.json) · [Intermediate variant patches](assets/dynamic-nishio-benchmark/optimized/javascript/patches/)

### 3.3 Native finalists: SIMD, bit extraction and machine-level choices

The aggressive C, C++, Rust and Assembly entries are independent implementations of the same search contract. The original C++ baseline shares a C-compatible core; the final C++ entry does not. The finalists share the high-level lessons from JS (compact state, cached geometry, derived-state cloning, incremental indexes, stable MRV), while adding explicit architecture-specific primitives.

**C (GCC):** direct AVX-512 confinement scans (`LOCK_SIMD`), vector 16-bit VPOPCNTW for pair/triple and nested-MRV eligibility (`SUBSET_SIMD`, `NESTED_SIMD`), BMI2 PEXT for mapping sparse candidate fields into compact unit coordinates, scalar POPCNT/TZCNT for cardinality and ordered bit extraction. The selected build requests 512-bit vector preference. First-single bitsets and subset/confinement tables avoid repeated board scans; derived state is copied directly.

**C++ (G++):** independent C++20 design. Compile-time geometry and template-specialized static/dynamic propagation; AVX-512BITALG processes 32 word lanes for shared pair/triple eligibility maps, BMI2 PEXT projects positions, and vector confinement masks prefilter possible steps. Peer updates select actual candidate positions instead of indiscriminately touching every peer. Hot three-unit clearing is unrolled. The C++ source uses LTO and Znver4 tuning, not the baseline's shared C include.

**Rust (rustc):** u16 candidate and position masks, explicit AVX512BW lane confinement, AVX512BITALG VPOPCNTW, BMI2 PEXT; compact copied state, indexed singles, selective peer updates and stable MRV. Release unchecked indexing is bounded by immutable geometry and mask ranges; zero masks are excluded before trailing-bit extraction. The checked diagnostic build verifies index bounds and mask classification/eligibility over all 512 low-nine-bit values, along with single-hot PEXT field extraction.

**Handwritten x86-64 Assembly (GAS Intel syntax):** 1,342 manually authored lines implement initialization, outer search, all nine base subrules, nested MRV, candidate transitions, contradiction checks and Naked Singles. Explicit AVX-512F 16×32-bit confinement tests, BMI bit operations, scalar POPCNT/TZCNT, unrolled position updates and derived-state cloning. The 59-line C wrapper supplies immutable geometry, timing, output, post-checks and canaries only. The assembled object's unresolved symbols are strictly geometry/combination/confinement data; it makes no C/C++ solver callback. This is not compiler-generated assembly presented as a manual implementation.

Why these instructions matter:

- `VPOPCNTW`: compute population counts for many 16-bit candidate masks at once; build eligibility masks for exact cardinality before walking eligible candidates in original order.
- `VPTESTMW` / `VPTESTNMW` and `VPTESTMD` / `VPTESTNMD`: AVX-512 vector test instructions produce lane masks for intersections or confinement predicates. Precompute row/column/box segments; scan candidates in SIMD, then choose the first legal action in the original order.
- `PEXT`: BMI2 parallel extract compresses selected bit positions into consecutive low bits without a per-position loop. `TZCNT` finds the lowest eligible set bit (preserving enumeration order); `BLSR` clears it. `SHLX`, `ANDN`, POPCNT help with bit construction, complement masking and counts.
- **No redundant fact history in C's selected build:** under the exact finder contract a fill targets a currently empty cell with a present candidate; removals target only present candidates and repeated removal is idempotent. Placement clears peer candidates. The old explicit fact-history guard is therefore redundant for these generated actions; incremental masks and contradiction tests remain. This is not permission to remove it from a general-purpose solver that accepts stale/malformed actions or other techniques.

The final build is explicitly hardware-specific. Disassembly confirms actual instruction use (static counts of occurrences, **not retired instructions or cycles**): C has 20 VPOPCNTW, 11 VPTESTMW and 5 PEXT occurrences; C++ 13 VPOPCNTW, 9 VPTESTNMW and 12 PEXT; Rust 47 VPOPCNTW, 21 VPTESTNMW and 12 PEXT; ASM 2 VPTESTMD and 9 VPTESTNMD with 12 scalar POPCNT. See [instruction audit](assets/dynamic-nishio-benchmark/results/native/instruction-audit.json).

PGO and alternative vector widths were explored, but **no PGO** is used by the final four builds. Build flags and exact reproduction commands are in the [asset guide](assets/dynamic-nishio-benchmark/README.md#optimized-native-finals).

### 3.4 What the results do and do not establish

C won **19/21** randomized matched fresh rounds and had the best median in all three warm blocks. Rust and C++ won one each; their latency ranges overlap. The winning C median corresponds to about 1.79 million propagation-core entries per second. Against their earlier baselines, C improved about 35.3×, Rust 44.2× and C++ 23.7×; those ratios reflect changed representations and different timing campaigns.

The manual assembly result is especially valuable: specifying the CPU instructions directly does not guarantee acceleration. Its dword confinement lanes versus the other contestants' word lanes, independent state layout, branch structure and register allocation may matter. Compiler optimizers have freedom to inline, hoist, schedule, eliminate and vectorize across functions. All four ultimately execute machine instructions. The experiment has no isolation ablation or hardware counters that would attribute the difference to one specific cause.

The optimized JS winner beat the earlier unoptimized C++ port; after native retuning it trails all four. That reversal is more instructive than a language reputation contest. Kotlin and Java share a JVM, Lua and LuaJIT share syntax-adapted search, and the slower interpreted/shell results represent their specific runtimes and data structures, not an inherent upper bound.

## 4. Measurement protocol and correctness evidence

### 4.1 Hardware and campaigns

Linux x86-64 cloud, reported AMD EPYC 9V74 CPU model. All solving is single-worker and fresh processes are measured sequentially. Virtualized scheduling and frequency/cache contention are not controlled. No memory, energy or cross-platform speed claim is made.

- **Initial baseline:** three fresh processes per nine non-JS implementation, shuffled seed 6790; historical archive JS retained without retiming. JVM OpenJDK 21.0.13.1 with `-XX:ActiveProcessorCount=1 -Xms128m -Xmx1g`, Go `GOAMD64=v1` / `GOMAXPROCS=1`, .NET `DOTNET_PROCESSOR_COUNT=1`. Baseline C/C++ use GCC/G++14.2.0 -O3, Rust -O, Kotlin target 21, .NET Release, Python standard library. AS/WASM executes the existing binary, not a new port.
- **Additional baselines:** Swift -O (three fresh samples); LuaJIT, PUC Lua, PHP, Ruby and later PowerShell full completion each one sequential sample. Native Lua uses signed 64-bit integers/tables; LuaJIT uses 32-bit bit.* operands; Swift UInt32; PHP signed native integers/arrays; Ruby tagged Integer + array/Hash; PowerShell Int32 and .NET collections. These are runtime-appropriate representations, all with nine effective candidate bits.
- **JS optimization:** Node 24.24.0, six variants × seven fresh processes, deterministic shuffled seed 6790; three variants × eleven repeat solves (first discarded). Timers exclude one-time geometry/module setup and output formatting. All 42 fresh and 33 warm-up/repeated solves match the canonical rows.
- **Native finals:** AVX-512F/BW/VL/BITALG, BMI1/2, POPCNT visible; one solver worker pinned to vCPU 3 (`taskset -c 3`). 21 fresh shuffled rounds × four finalists = 84 exact traces. Three repeat-process blocks per finalist × 31 solves = 372 executions, discard first per block, leaving 90 timing samples per entrant. Every execution verified aggregate counts, each designated block trace exact. Fresh and warm timers include snapshots, exclude startup and serialization; minor initial-board setup differences remain.

The [archived WASM HTML](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/Sudoku%20v3.23.3-rc.3%20-%20WASM.html) contains the original module (SHA-256 `009d0805c461df9a49b7015b642fc9e8a6dd5f0503a957f4606639b39ccf6a1a`), AssemblyScript 0.27.31 optimize level 3/incremental runtime. Its u16 storage uses i32 WASM arithmetic. The baseline C/C++/Rust/JVM/Go ports use 32-bit masks, Python arbitrary integer values constrained to nine bits. Baseline ports omit unused UI/proof metadata, so trace parity does not guarantee identical per-call operation counts.

### 4.2 Shells: complete versus incomplete

PowerShell's initial concurrent 120-second cap produced only ten exact eliminations (30,969 completed-search calls plus 3,103 in-flight). The later full 300-second-cap trial completed in 133,574.215 ms; genuine PowerShell classes/functions and standard collections, no Add-Type C# program, P/Invoke or external solver.

GNU Bash's original-board trial timed out after 120 seconds (exit 124) with 1,485 in-flight calls and **zero completed actions**; the first reference elimination needs 1,528 calls. An action-application arithmetic defect not reached in that trial was corrected later. Starting the corrected source from the exact candidate state after step 193 resulted in 64/64 matching suffix rows (four DFC eliminations, 60 fills, 241 calls, peak 61; 22.659445 s). This is not a full-board solve or a basis for estimating one; the solver consumes only the seeded state, not future deductions. [Shell evidence](assets/dynamic-nishio-benchmark/results/additional/) retains full, partial and seeded records.

### 4.3 Exact trace, diagnostics and research boundary

The canonical TSV contains 1-based step, E/F, zero-based cell, digit, calls, board and 81 masks. Its SHA-256 is `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`. The [untouched original JSONL](assets/dynamic-nishio-benchmark/verification/deferred.jsonl) also records before-state and per-action timing. Independent MRV solution enumeration and replay establish a unique answer and **zero incorrect accepted eliminations or placements**. The parity checker compares complete 257-row traces, not just final answers or aggregate search counts.

C and C++ passed separate AddressSanitizer + UndefinedBehaviorSanitizer diagnostic builds (leak checking disabled in the restricted environment). Rust passed checked-index parity and mask/PEXT property checks. Assembly passed a SysV ABI probe for callee-saved GPRs/stack pointer and guard canaries; it is not covered by ordinary C sanitizer instrumentation. Diagnostics were not included in timing results. [Diagnostic hashes and logs](assets/dynamic-nishio-benchmark/results/native/).

These tests establish exact behavior on this fixed workload, not general proof of algorithmic soundness or completeness. Dynamic Nishio compresses substantial hypothetical search into one nominal deduction; producing correct results does not make that historical technique classification standard or human-scaled. The [earlier solver research](SUDOKU-SOLVER-RESEARCH.md) explains the standardization boundary. This experiment neither rehabilitates misleading forcing-chain scores nor adds the legacy algorithm to the production engine.

## 5. Reproduction and data provenance

The [asset directory](assets/dynamic-nishio-benchmark/README.md) separates baseline ports, optimized implementations, verification artifacts and measured data. All project sources, patches, runtime metadata, raw samples, profiles, diagnostics and trace records have been retained. The [pre-reorganization report and source tree](https://github.com/Serpens-HBC672/Sudoku-Research/tree/e656d9604d7608d5bb5d87f2cf4963ca7499b8df) preserve the original experiment phases and original file paths. Relocated JS sources only change reference/output paths; historical and relocated variant hashes are maintained separately. Rankings use historical measurements, not new timings from this editorial reorganization.

The legacy JS engine was built by the maintainer with Claude; the archived AS/WASM module is reproduced as shipped. The standalone experimental ports, measurements and report were produced with OpenAI Dot assistance. No production Android, Rust technique registry, scoring, JNI, lifecycle, build/release code, executable binaries or SDK archives are altered by this research.
