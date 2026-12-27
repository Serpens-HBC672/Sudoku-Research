# Reproducing the Hardest 1905 study

[Research report](RESEARCH.md) · [Studio case dossier](CASES.md) · [Checksums](SHA256SUMS)

Use this directory as the working directory. Analysis needs Python 3.10+ and the repository’s [Tdoku streams](../../assets/tdoku/README.md). Only plot generation uses Matplotlib. The archive is self-contained for statistical analysis and candidate checks. No executable, third-party JAR, private Studio harness, or live Actions artifact is needed.

## Audit the archive

```sh
sha256sum -c SHA256SUMS
python3 scripts/unique.py
python3 scripts/audit.py
sha256sum -c SHA256SUMS
python3 scripts/case.py 258 > /tmp/ss-258.json
# Optional, overwrites the four PNGs. Rendering can vary with Matplotlib and fonts.
python3 scripts/figures.py
```

The exact-cover checker builds 729 possible placements and 324 cell, row-digit, column-digit and box-digit constraints. It branches on the least populated remaining constraint and stops at two completions. It compares with the recorded answer **after** searching. It independently checks the 721 paired inputs. For the full set 5 population, the Rust runner checked uniqueness and each applied state during the original run.

The audit checks stream hashes, trace coverage, reveal counts and positions, the score cross-check, recorded candidate counts, joined IDs, answer retention at paired endpoints and every pre-error exclusion in the 45 Studio cases. It regenerates the derived CSVs. The Rust archive holds technique names and pre-reveal snapshots, so reconstructing arbitrary intermediate Rust conclusions requires rerunning the solver. HoDoKu records preserve terminal states. The Studio public records only include full conclusion lists for the 45 rejected cases.

## Files and identifiers

IDs are local to the indicated set, start at 1 and skip comment lines. Use the exact stream SHA-256 in [the dataset manifest](../../assets/tdoku/SHA256SUMS). Dots and zeros encode blanks. Keep grid strings as text when importing spreadsheets.

| File | Unit and use |
|---|---|
| [rust5.jsonl.gz](data/rust5.jsonl.gz), [rust6.jsonl.gz](data/rust6.jsonl.gz) | One complete Rust trace per ID. The redundant original puzzle field is supplied by the pinned input. Reveal snapshots precede the numbered action. SE weights use hundredths. Times use microseconds. |
| [local-prefix.csv](data/local-prefix.csv) | Independent local pure replay timings and endpoint digests for 721 set 5 and 375 set 6 cases. Hash the UTF-8 string `grid|masks|trace`, with decimal masks and technique keys each joined by single spaces. A finished path uses `||trace`. |
| [paths.csv](data/paths.csv) | One row per set 5 ID. Prefix counts logical moves before the first reveal, or the full path for a pure solve. Phase is pure, zero, elimination only, or filled. |
| [techniques.csv](data/techniques.csv) | Selected keys, including the separate reveal action. Coverage counts a key at most once per puzzle in each column. |
| [classics.jsonl](data/classics.jsonl) | Additional local replay of [fixtures 21–24](../../fixtures/benchmark.txt) with the same driver. Separate ID space. |
| [studio.tsv](data/studio.tsv) | Independent solution, outcome, step count, milliseconds, rejected label and accepted technique sequence. Hard termination has count NA. |
| [Default](data/hodoku-default.tsv) and [expanded](data/hodoku-expanded.tsv) | HoDoKu terminal grid, decimal masks separated by spaces, step labels and microseconds. |
| [comparison.csv](data/comparison.csv) | Paired endpoints and outcomes. `rust` or `hd` means that engine has strictly narrower domains. `mixed` means neither contains the other. |
| [shared-zero.csv](data/shared-zero.csv) | Rust and both HoDoKu profiles took zero steps, Studio naturally gave up with zero accepted steps. |
| [rejected-index.csv](data/rejected-index.csv), [rejections.jsonl](data/rejections.jsonl) | Rejected step numbers, disputed eliminations and line numbers, then the original 45 JSON witnesses with givens, solutions, all prior conclusions, candidate snapshots and complete rejected findings. |

## Collect fresh runs

### Rust

Use a separate checkout at [d3b6215](https://github.com/Serpens-HBC672/Sudoku-Research/commit/d3b621523fb42c4c60249c01f9e4e213bab5b660) for the engine. With Rust 1.88.0, from the repository root run

```sh
cargo build --manifest-path native/Cargo.toml --release --locked -p sudoku-core --example research
awk 'length==81 && !/^#/ {gsub(/\./,"0"); print ++n,$0}' assets/tdoku/data/puzzles5_* |
  native/target/release/examples/research > /tmp/rust5.jsonl
```

Use the same command with `puzzles6_*` for the control. Compare by ID, excluding timing and normalizing the puzzle field. The [manual workflow](../../.github/workflows/research.yml) used dataset 5, limit 0, seed 42, 20 shards. [Run 51994990103](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/51994990103) ran from 19:10:30 to 19:26:24 UTC on 26 December 2026. Artifact 17931480926 had ZIP SHA-256 `4713bdd176b0ed81bce39586af9c6f955305b1882bf90baf953a5118cc5ba7b0`. Set 6 was a local two-worker validation on base b7b00a0 with the then-new research example. The comparison used [the pure replay helper](../../native/core/tests/support/mod.rs) with the same order, omitting bruteForce.

### HoDoKu

Use JDK 21 and the [PseudoFish HoDoKu 2.3.0 release JAR](https://github.com/PseudoFish/Hodoku/releases/download/2.3.0/Hodoku.jar), SHA-256 `a6178f3317b09ecc21485b5dfbbfcfd8facbe3a5512e8243ba32d457608c0976`. Set JAR to its absolute path. Run the independent uniqueness check above first. The [Java driver](scripts/Batch.java) marks verified givens valid and passes no solution to HoDoKu.

```sh
D=$(mktemp -d)
python3 - <<'PY' > "$D/input"
import csv
from pathlib import Path
p = next(Path('../../assets/tdoku/data').glob('puzzles5_*')).read_text().replace('.', '0').splitlines()
for r in csv.DictReader(open('data/hodoku-default.tsv'), delimiter='\t'):
    print(r['id'], p[int(r['id'])-1])
PY
javac -d "$D" -cp "$JAR" scripts/Batch.java
cd "$D"
for mode in default expanded; do
  mkdir "$mode"
  flags=""
  if [ "$mode" = expanded ]; then flags=all; fi
  java -Djava.awt.headless=true -Duser.language=en -Djava.io.tmpdir="$D/$mode" \
    -Xmx2g -cp "$D:$JAR" Batch $flags < input > "$mode.csv" 2> "$mode.log"
done
```

Output columns are ID, end reason, microseconds, grid, masks, trace. Parse numeric ID rows only. The original default run emitted a startup settings message before the data. The expanded run combined rows 1–410 and 411–721 from separate JVMs using the same profile. Both profiles logged four `Too many candidates (setCell() - Hidden Single` warnings from `TablingSolver.getRetIndicesForHouse`. We checked final grids and masks, without assigning warnings to individual puzzles. Compare logical endpoints independently of JVM timings.

### Sudoku Studio

[Original public record](https://github.com/Serpens-HBC672/Sudoku-Research/blob/05d1bf9cc0b0ab102b6c27cf4b2ce2804d488169/Look%20Here%2C%20Codex.md) · [upstream revision](https://github.com/kyoyama-kazusa/Sudoku/tree/af01a1a7c35649b0e4a439d3be735c113ea20fd4) · [archival member hashes](data/ss-source-hashes.txt)

The contributor ran a Release build of Sudoku.Analytics 3.5.0.0 under .NET SDK 11.0.101 and runtime 11.0.1 on Debian 13 x64, AMD EPYC 9V74, nine exposed logical CPUs. The contributor reported matching 1,122 files to upstream Git blobs without editing solver implementation. Eight independent workers each processed puzzles sequentially with a fresh analyzer. Use the [case protocol](CASES.md#reproduction-protocol) and 57 remaining searchers. The 708 three- and four-reveal cases were shuffled with Python Random(42), then the 13 five-reveal cases ran separately. Request cooperative cancellation at 20 s and terminate at 35 s. Preserve the distinction between returned cancellation and missing trace. Timing-sensitive outcomes may change.

The two batches took 1,696.464 and 55.963 seconds wall time. The contributor’s C MRV checker counted up to two completions and checked all returned applied conclusions. The original private package remains with the maintainer. Its hashes document provenance only. Public evidence here supports an independent witness check, not a byte-identical rebuild of the original harness. The separate seed-42 pilot sampled 20 Rust zero-step cases under a 160 s aggregate cap. Only 13 returned. Its three rejected findings (#406, #4051, #23254) are excluded from all 721-case totals.
