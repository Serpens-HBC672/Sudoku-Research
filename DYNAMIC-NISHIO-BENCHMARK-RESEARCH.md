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
