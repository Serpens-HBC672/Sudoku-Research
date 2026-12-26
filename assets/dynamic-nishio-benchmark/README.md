# Dynamic Nishio benchmark: sources and reproduction

[Unified ranking and technical research](../../DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md). These text-only experimental programs are independent of the production Android/Rust engine.

## Directory guide

| Directory | Contents |
| --- | --- |
| [baseline/](baseline/) | Pinned JS/AS-WASM preparation, baseline runners and all language ports organized by language |
| [optimized/javascript/](optimized/javascript/) | Winning pure JS, base implementation, intermediate variant patches and regeneration/hot-path experiments |
| [optimized/native/](optimized/native/) | Final C, independent C++, Rust, and handwritten x86-64 Assembly sources, matched timing runner |
| [verification/](verification/) | Immutable canonical TSV, original JSONL, independent MRV/replay and exact-trace checkers |
| [results/baseline/](results/baseline/) | Historical JS sample and initial nine-port timings |
| [results/additional/](results/additional/) | Swift, Lua/LuaJIT, PHP, Ruby, PowerShell/Bash evidence and runtime versions |
| [results/javascript/](results/javascript/) | Archive patch samples, all intermediate and best JS measurements, profiles, original source hashes |
| [results/native/](results/native/) | All matched fresh/warm rounds, instruction audit, diagnostic evidence |
| [results/relocation.json](results/relocation.json) | Previous paths, original and relocated SHA-256 values; unchanged results retain identical bytes |

Canonical columns: 1-based step, E/F, zero-based row-major cell, digit (1–9), propagation calls, 81-digit board, 81 comma-separated candidate masks. Reference SHA-256: `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`. The reference is used only to compare output, never to choose a deduction (the explicitly seeded Bash suffix diagnostic is not a full-board comparison).

Run all commands from this asset directory unless a subshell changes directory. Install the specified historical compilers/runtimes independently; no SDKs or binaries are stored here. Generated traces and newly measured samples go to ignored working files, **not** to the published results or canonical reference.

## Independent reference checks

```sh
python3 verification/verify_reference.py
python3 verification/verify_all.py
python3 verification/leaderboard.py
# Confirm preserved shell artifacts:
python3 verification/verify.py results/additional/powershell-full.tsv
python3 verification/verify-trace.py results/additional/powershell-120s.tsv
python3 verification/verify-trace.py --offset 193 results/additional/bash-seed193.tsv
```

The full checker (`verify.py`) requires all 257 normalized rows, whereas `verify-trace.py` deliberately admits a prefix or seeded suffix for bounded diagnostics. `verify_all.py` also handles original C/C++ before-state fields and independently derives the canonical rows from JSONL without overwriting them.

## Baselines

### JS and archived AS/WASM

```sh
python3 baseline/prepare-legacy.py
# Optional archive replay; the published original JS timing is not replaced:
(cd baseline && node replay.mjs deferred)
# AS/WASM uses the shipped module, not a new build.
node baseline/ports/wasm/bench.mjs > baseline/wasm-trace.tsv
python3 verification/verify_all.py baseline/wasm-trace.tsv
```

`prepare-legacy.py` obtains the pinned public historical JS oracle, loader, bridge and HTML, verifies Git blob hashes and extracts the embedded WASM module checked by SHA-256. The replay writes fresh JSON/JSONL into the baseline working directory; the archived original JSONL remains in verification.

### Standalone ports

```sh
(
cd baseline
rustc -O --edition 2021 ports/rust/main.rs -o ports/rust/nishio-rust
gcc -O3 -std=c17 -Wall -Wextra -Wpedantic ports/c/nishio.c -o ports/c/nishio
g++ -O3 -std=c++17 -Wall -Wextra -Wpedantic ports/cpp/nishio.cpp -o ports/cpp/nishio
dotnet build ports/csharp/Benchmark.csproj -c Release
# Historical Java test: Eclipse compiler 3.43.0 with target 21.
java -jar ecj.jar -21 -proc:none ports/java/Nishio.java
kotlinc ports/kotlin/Nishio.kt -jvm-target 21 -include-runtime -d ports/kotlin/nishio.jar
GOTOOLCHAIN=local go build -trimpath -o ports/go/nishio-go ports/go/main.go
python3 measure.py
)
```

`measure.py` runs the nine non-JS baselines, one fresh process per trial and three rounds seeded 6790, comparing every row. The original C++ entry is C-compatible shared source; the final optimized C++ is independent. See [baseline results](results/baseline/timings.json) for historical command/cwd fields, relative to the old benchmark root (now `baseline/`).

### Additional runtimes and shells

```sh
(
cd baseline
swiftc -O ports/swift/main.swift -o ports/swift/nishio-swift
python3 ports/lua/make_luajit.py
python3 measure-extra.py
# Run shell tests independently (potentially slow).
pwsh -NoLogo -NoProfile -File ports/powershell/benchmark.ps1 -LimitSeconds 300 -Trace ps-full.tsv
timeout --signal=TERM --kill-after=5s 120s bash ports/bash/nishio.sh > bash-limited.tsv 2> bash-limited.log
# Seeded suffix diagnostic, NOT an original-board measurement:
bash ports/bash/nishio.sh --seed-after 193 ../verification/canonical.tsv > bash-seed.tsv
)
python3 verification/verify.py baseline/ps-full.tsv
python3 verification/verify-trace.py --offset 193 baseline/bash-seed.tsv
```

The Bash timeout may return exit 124; retain its progress log. LuaJIT generator produces syntax-equivalent source. PHP uses OPcache CLI disabled, Ruby standard MRI without JIT. See [runtime versions](results/additional/runtime-versions.json); the older partial shell timings are separate from sequential complete measurements.

## Optimized JavaScript

```sh
python3 optimized/javascript/derive-variants.py
node optimized/javascript/optimized-transition.mjs 1
node optimized/javascript/optimized-transition.mjs 11
python3 optimized/javascript/measure-optimized.py
# Optional: reproduce isolated archive-patch experiments:
python3 baseline/prepare-legacy.py
node optimized/javascript/legacy-variants.mjs arrayMask
node optimized/javascript/legacy-variants.mjs directMask
```

`optimized-transition.mjs` is the winning standalone pure JS implementation; `optimized.mjs` is the compact experimental base, not the original archived JS. Four patch files generate intermediate variants. The regenerated sources' hashes are checked against [relocated hashes](optimized/javascript/variant-hashes.json). Only reference and output file paths changed when reorganized; the [original hashes](results/javascript/variant-hashes.json) match the pinned [pre-reorganization tree](https://github.com/Serpens-HBC672/Sudoku-Research/tree/e656d9604d7608d5bb5d87f2cf4963ca7499b8df). All published timing JSONs are unchanged, including the historic variant names. New measurements go in the ignored `optimized/javascript/measurements/`.

## Optimized native finals

The builds below assume an x86-64 CPU exposing AVX-512F/BW/VL/BITALG, BMI1/2, and POPCNT. GCC/G++ 14.2.0, GNU as 2.44, rustc 1.101.0 were measured. Use an available CPU in place of logical CPU 3 on other machines. Do not execute ISA-specific builds on hardware missing the required extensions. No PGO in the chosen builds.

```sh
(
cd optimized/native
gcc -O3 -march=native -mprefer-vector-width=512 -flto -std=c17 -Wall -Wextra -Wpedantic -DLOCK_SIMD -DSUBSET_SIMD -DNESTED_SIMD -DNO_FACT_HISTORY ports/c/nishio.c -o ports/c/nishio
g++ -std=c++20 -O3 -march=znver4 -flto -DNDEBUG ports/cpp/nishio.cpp -o ports/cpp/nishio-cpp
rustc --edition 2021 -O -C target-cpu=native -C lto=fat -C codegen-units=1 -C panic=abort ports/rust/optimized.rs -o ports/rust/nishio-rust
gcc -O2 -Wall -Wextra -no-pie ports/asm/wrapper.c ports/asm/core.S -o ports/asm/nishio-asm
python3 measure-native.py --cpu 3
# ABI/guard check (outside timed finals).
ports/asm/nishio-asm 1 --abi-probe --trace > asm-diagnostic.tsv
)
python3 verification/verify.py optimized/native/asm-diagnostic.tsv
```

The runner validates exact designated traces and counts in all runs; fresh and repeat-process samples are kept separately. C and C++ diagnostic builds used equivalent feature flags with `-O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer` (leak checking disabled in the restricted environment). Rust checked diagnostic used `-C debug-assertions=yes` with its release flags. The assembly ABI probe is not a sanitizer. See [source and diagnostic hashes](results/native/source-and-diagnostic-hashes.json): source paths in that original evidence are relative to `optimized/native/`, not the former finals directory. The assembly core has only immutable data symbol dependencies; C wrapper does not implement a solver.

The entire earlier benchmark layout and reports remain accessible at the pinned [original commit](https://github.com/Serpens-HBC672/Sudoku-Research/tree/e656d9604d7608d5bb5d87f2cf4963ca7499b8df). Research ports are never built into the Android app or included in releases.
