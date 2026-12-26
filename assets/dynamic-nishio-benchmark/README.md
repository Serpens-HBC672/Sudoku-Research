# Dynamic Nishio language benchmark: reproducibility assets

Read the [research report](../../DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md) before comparing times. These are isolated research programs, never the Android or current native solver. All source is portable text; compiled binaries, SDKs and downloaded archival HTML/WASM are intentionally not committed.

## Fixed input and exact oracle

- `deferred.jsonl`: 257 original JS actions (197 eliminations then 60 fills), including before/after candidate masks and per-action calls; includes historical timing fields.
- `canonical.tsv`: normalized reference; SHA-256 `c4681f38f96af815aca9d6505eedb43db92de227e6e379d91df218a6a6f997dd`.
- `js-baseline.json`: the single original JS measurement; no JS rerun to produce the published comparison.
- `timings.json`: sequential timing samples, with path names normalized for publication.
- `verify_reference.py`: independent MRV uniqueness and complete replay validation.
- `verify_all.py`: checks every action, budget count, board and 81 masks against the original trace; C/C++ also includes before snapshots.
- `measure.py`: runner matching the timed experiment with portable SDK commands. Output files are generated in `measurements/`.

Canonical columns (tab-separated): 1-based step, E/F, zero-based row-major cell, digit (1–9), propagation calls, 81-digit board, 81 comma-separated candidate masks. The reference is used for verification **after** the timed solve, not for input to a search.

## Reproduce the archived variants

From this directory, retrieve the pinned public historical artifacts only:

```sh
python3 verify_reference.py
python3 prepare-legacy.py
# Optional: rerun JS only when explicitly desired (overwrites deferred.json/JSONL).
# Back up deferred.jsonl before doing so.
node replay.mjs deferred
# AS/WASM: executes the previously shipped binary, not a new port.
node ports/wasm/bench.mjs > wasm-trace.tsv
python3 verify_all.py wasm-trace.tsv
```

The V8/Node wrapper and AssemblyScript bridge are historical Git objects checked by hash; WASM is extracted from the archived integrated HTML and verified by SHA-256.

## Build the standalone ports

Install the indicated compilers/runtimes (see report for precise versions). Run from this directory:

```sh
rustc -O --edition 2021 ports/rust/main.rs -o ports/rust/nishio-rust
gcc -O3 -std=c17 -Wall -Wextra -Wpedantic ports/c/nishio.c -o ports/c/nishio
g++ -O3 -std=c++17 -Wall -Wextra -Wpedantic ports/cpp/nishio.cpp -o ports/cpp/nishio
dotnet build ports/csharp/Benchmark.csproj -c Release
# The test used the Eclipse Java compiler, release 21 (javac is also a build option):
java -jar ecj.jar -21 -proc:none ports/java/Nishio.java
kotlinc ports/kotlin/Nishio.kt -jvm-target 21 -include-runtime -d ports/kotlin/nishio.jar
GOTOOLCHAIN=local go build -trimpath -o ports/go/nishio-go ports/go/main.go
python3 measure.py
```

The runner invokes one fresh process per measured trial and checks the full trace; 3 rounds in a fixed pseudorandom order (seed 6790). It intentionally does not rerun JavaScript. Python uses the standard library only. C++ is a shared-source C-compatible algorithm compiled as C++17 with native C++ sorting/timing; the result is not claimed to be an independent idiomatic reimplementation.

The report identifies differences in representation, proof metadata, and measurement scope. These programs are not intended to define a universal programming-language ranking, or to expand the main app's registered logic.
