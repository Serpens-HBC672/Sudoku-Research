# Puzzle #33 · Evidence and reproduction

[Read the report](RESEARCH.md) · [Original challenge](../hardest-1905/RESEARCH.md#how-much-of-sudoku-remains-unexplored) · [Original comparison](../hardest-1905/data/comparison.csv)

**Contributor:** [klcc230](https://github.com/klcc230), using Google's Gemini 4 Neon as reported to the project. The three files in [submission/](submission/) are preserved as received. The project supplied the independent checks and legacy replay in [scripts/](scripts/) and [data/](data/), with OpenAI Codex assistance. No solver change accompanies this study.

| Submitted file | Purpose |
|---|---|
| [README.md](submission/README.md) | Chinese opening proof and description of the discovery method |
| [puzzle33_complete_solution.md](submission/puzzle33_complete_solution.md) | Ten breakthroughs and 58 closing steps |
| [verify_puzzle33_complete.js](submission/verify_puzzle33_complete.js) | Executable certificate for both the opening and the rest of the solution |

The original opening note mentions a separate opening-only JS file and Rust example. Neither was in the three-file submission. Use the complete JS file above. Our Rust probe measures the native solver's response to prior eliminations and does not verify the submitted proof.

## Check the evidence

Run from this directory with Python 3.10+ (assertions enabled) and Node.js (tested with v24.22.3). No third-party packages are required for the JS and Python checks.

```sh
sha256sum -c SHA256SUMS
node submission/verify_puzzle33_complete.js
python3 scripts/check.py
python3 scripts/templates.py
```

The Python checker reads the pinned JS step arrays by line number without executing the JS. The control flow and some individual moves are transcribed from the proof. The checksum matters because this is a checker for one certificate. It should finish with the grid beginning 983761542. The template program enumerates partial placements from the givens alone and prints the exceptional tuple and all nine deletions. It also checks all 255 digit groups of sizes one through four from the unchanged opening. Only 3689 should appear as productive. It does not count full solutions.

For the original three-engine observations run `(cd ../hardest-1905 && python3 scripts/case.py 33)`. The [earlier reproduction guide](../hardest-1905/README.md) documents the source versions and settings.

## Replay the retired web solver

From this directory, use a temporary folder for the two archived files. The replay checks both Git blob identifiers before loading the original Node VM harness.

```sh
set -eu
tmp=$(mktemp -d)
base=https://raw.githubusercontent.com/Serpens-HBC672/Sudoku-Research/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration
mkdir -p "$tmp/tests" "$tmp/oracle"
for path in tests/load-oracle.mjs oracle/sudoku.html
do
    curl -fsSL "$base/$path" -o "$tmp/$path"
done
node scripts/legacy.mjs "$tmp" > "$tmp/legacy.csv"
diff -u data/legacy.csv "$tmp/legacy.csv"
```

Each CSV row is one accepted action in order. Coordinates are one-based. Multiple deletions in a single action are space-separated. Calls are measured by replaying the four dynamic Nishio hits on their original snapshots. Blank fields mean unmeasured. The winning assumption count is included in the search count. The harness uses the answer for checks and an Exocet filter. The separate opening probes and the four dynamic replays take no answer.

## Probe the native solver

Use a disposable export of the tested core at e13d816. Run the following from this directory with Git, Cargo and the repository toolchain installed. The export requires the commit locally. Cargo may download dependencies.

```sh
set -eu
tmp=$(mktemp -d)
git -C ../.. archive e13d816d94656326a2281884f899ef82719c474a native rust-toolchain.toml > "$tmp/source.tar"
tar -xf "$tmp/source.tar" -C "$tmp"
cp scripts/probe.rs "$tmp/native/core/examples/probe33.rs"
(cd "$tmp" && cargo run --locked --release --manifest-path native/Cargo.toml -p sudoku-core --example probe33)
```

Expect 57 empty cells, zero further steps and 216, 215 and 207 candidates respectively. The exclusions are supplied as board state. The probe does not add a template technique to Rust.
