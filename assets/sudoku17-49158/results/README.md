# Complete 17-clue corpus: native solver evaluation

This is a results-only snapshot of the Rust native solver in
[commit 3ccf284](https://github.com/Serpens-HBC672/Sudoku-Research/tree/3ccf284ac33f96ab516ba16004f6f0349269f7ba),
using every one of the 49,158 lines in [puzzles.txt](../puzzles.txt).
See the [dataset attribution and license](../LICENSE.md).
No engine source, JNI, Android code, or puzzle input was changed for this benchmark.

## Outcome

- 49,158/49,158 solved; 49,158 unique solutions independently retrieved and checked against every given and Sudoku constraint.
- 69 registered logical technique IDs plus the explicitly enabled Brute Force fallback (70 catalog entries). **Zero** fallback placements were used.
- 3,291,681 verified deduction steps. Maximum project SE-style rating: 9.20 (Braid; source lines 29026, 30042 and 48704).
- Single assessment worker on Linux x86_64, AMD EPYC 9V45, Rust 1.88.0, Cargo release profile with locked dependencies: 20.823 s batch wall time; sum of individual assessment times 17.150735 s. These are results for this particular environment, not Android-device timings.

## Method

A temporary Rust batch driver parsed each original puzzle with `Grid::parse`
and called `techniques::evaluate_with_fallback(grid, BruteForceSolver::Dlx, true)`.
The unmodified production rating implementation first verifies the unique solution
using DLX, then searches logical finders in stable ascending order of SE weight
and base points; if no logical move is available, the enabled fallback reveals
one cell and resumes logical inference. The answer is used to validate every
deduction. This is the project's rating formula, not a fresh run of the
original Sudoku Explainer, YZF solver, or HoDoKu programs.

The driver separately retrieved the unique answer for display and verified
every output solution against the clues and standard Sudoku constraints.
The rating API returns a solved flag rather than its internal final grid;
when that flag is true, its implementation guarantees the final grid equals
the unique reference solution, so `finalGrid` records that verified result.
Per-puzzle `elapsedNs` measures the production evaluation call only,
including initial uniqueness checking, but excluding parsing, independent
answer retrieval, JSON serialization and file I/O. There was one worker, so
other puzzles were not evaluated in parallel. Wall time includes the entire
driver execution. No results were discarded.

## Files and reading the records

[summary.json](summary.json) contains aggregate counts, SE histogram, hardest
technique histogram, timing statistics, and a manifest with a SHA-256 checksum
and count for each data file.
[technique-catalog.json](technique-catalog.json) reproduces the 70 registered
IDs and scoring weights from the evaluated source.

Results follow the application's SE tier boundaries through 5.49, with finer
divisions above 5.50. Only nonempty ranges exist as folders. Every data file
is JSON Lines (UTF-8), with **at most 500 puzzle records**, one JSON object per
line, ordered within each range by SE and then by original line number.

| Project SE range | Puzzle count | Files |
|---|---:|---:|
| 0.00–1.59 | 0 | 0 |
| 1.60–2.49 | 21,905 | 44 |
| 2.50–3.49 | 19,703 | 40 |
| 3.50–4.49 | 5,572 | 12 |
| 4.50–5.49 | 1,316 | 3 |
| 5.50–6.99 | 608 | 2 |
| 7.00–7.99 | 41 | 1 |
| 8.00–8.99 | 10 | 1 |
| 9.00–11.99 | 3 | 1 |
| 12.00+ (fallback score) | 0 | 0 |
| Total | 49,158 | 104 |

Each record includes:

- `id`: original one-based line number in the 49,158-puzzle asset, unchanged by grouping.
- `puzzle`: the exact 81-character source string (dots denote empty cells).
- `solution` and `finalGrid`: 81-digit solution and verified final grid.
- `se` and `seSum`: project SE-style peak and cumulative score in decimal form.
- `elapsedNs`, `elapsedMs`: same measured assessment latency in nanoseconds and milliseconds.
- `logicalOnly`: true if and only if no brute-force fallback placement was needed.
- `assessment`: the complete native serialized `Assessment` object, including:
  - `peak`, `sum`, `ed`, `ep`: exact fixed-point integer scores in hundredths (e.g. 920 = 9.20); `peak` is ER.
  - `steps`, `hardest`, `hardestCount`, `hardestLogical`, `bruteForceSteps`, `solved`.
  - `yzfSum`: cumulative project base points; `hodokuSum` and `hodokuSteps`: cumulative HoDoKu-style points and covered steps.
  - `familyPeaks`: highest-rated applied technique per tracked family (sets, chains, rank, fish); a missing family means no rated step from that family was used.

Puzzle and solution strings intentionally stay on one line rather than being
broken into nine rows within JSON. The original line number and unmodified
strings make importing, comparison, filtering, and reproduction straightforward.
A reader can render either string as nine rows of nine characters.
The native report is a score summary, not a full per-step proof trace.
