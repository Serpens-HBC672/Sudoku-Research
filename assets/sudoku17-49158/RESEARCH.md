# Research Report: Seventeen Clues, 49,158 Puzzles, and the Cost of Logical Deduction

**Sudoku-Research · Corpus-wide solver study · 23 December 2026**

## Abstract

A puzzle with seventeen givens is minimal in clue count, not necessarily difficult to solve. This distinction is central to the design of our Sudoku engine. We evaluated the complete 49,158-puzzle 17-clue collection descended from Gordon Royle's work, using the current native Rust rating engine and its unchanged catalog of 69 logical technique IDs plus the explicitly enabled Brute Force fallback.

All **49,158 puzzles were solved; none required a fallback placement**. The recorded replays contained 3,291,681 verified deduction steps. On a Linux x86_64 cloud machine, one Rust Release worker completed the full batch in 20.823 seconds, approximately 2,361 puzzles and 158,079 deduction steps per wall-clock second. Project SE-style peak ratings ranged from 2.30 to 9.20, despite the identical clue count in every puzzle.

The complete input, result records, scoring catalog, and timing summary are published in this directory. The result is a measurement of this engine on this particular corpus, not a claim that every Sudoku is logically solvable by the current technique registry or that the engine is faster than every other solver.

## 1. Research question: minimum clues are not maximum difficulty

The minimum-clue problem concerns uniqueness: how few initially placed digits are sufficient to determine a completed standard Sudoku grid? The exhaustive search of [McGuire, Tugemann and Civario](https://arxiv.org/abs/1201.0749) established that a uniquely solvable standard Sudoku cannot have only sixteen givens. Seventeen is therefore the minimum possible clue count.

Logical difficulty is a different question. It concerns the deductions necessary to move from the givens to the unique solution under a particular technique vocabulary and ordering. Two puzzles with exactly the same number of givens may expose entirely different candidate structures.

The maintainer's position before this experiment was that there is no good reason to assume a strong one-to-one relationship between clue count and solving difficulty. This is why our application exposes both clue-count selection and a technique-based difficulty assessment. The present benchmark tests a particularly informative consequence of that position: when the clue count is held constant at its mathematical minimum, do the required deductions and resulting ratings still vary substantially?

A fixed-clue-count dataset cannot estimate a correlation between clue count and difficulty across *different* clue counts. It can, however, establish that clue count alone is insufficient to determine difficulty within the tested population.

## 2. Corpus, engine and reproducibility

| Item | Specification |
|---|---|
| Input | [puzzles.txt](puzzles.txt), 49,158 lines, 17 givens per line |
| Corpus provenance | Gordon Royle, The University of Western Australia; subsequent community additions |
| Source archive | [Tdoku benchmark snapshot](https://github.com/t-dillon/tdoku/blob/af426180dc53aef89b82868e7b3fdfcf42165654/benchmarks/README.md) |
| Input Git blob | `639460af1969efe05ba733d1f85003f30002ce70` |
| Engine source | [3ccf284](https://github.com/Serpens-HBC672/Sudoku-Research/tree/3ccf284ac33f96ab516ba16004f6f0349269f7ba), `sudoku-core 0.1.0` |
| Rust catalog | 69 logical technique IDs; one explicit Brute Force fallback |
| Exact solver backend | DLX (the engine's default) |
| Fallback setting | Enabled |
| Compiler and execution | Rust 1.88.0, Release, locked dependencies, single assessment worker |
| Host | Linux x86_64 cloud environment, AMD EPYC 9V45 CPU model |
| Archived results | [65e25e5](https://github.com/Serpens-HBC672/Sudoku-Research/commit/65e25e53d3c5c96ae2286a2dbfd7debfe1d04547) |

The original collection reached 49,151 puzzles through Royle's research. The expanded collection contains seven additional puzzles found by the research community. As documented by Tdoku, the search for essentially distinct 17-clue puzzles was completed through exhaustive enumeration by community researchers, including champagne and blue. We rely on that published corpus history; our experiment does not redo the exhaustive equivalence-class enumeration. See the [dataset source and attribution notice](LICENSE.md).

The input is an exact extraction of the puzzle rows from Tdoku's benchmark archive, with its provenance header moved to the notice and line endings normalized. Its SHA-256 is:

```
0041377124d2982cbfdabfbf3f9ceab7649c975ade3ff731cdeaf799b7ad1b87
```

### Evaluation semantics

The batch driver used the production rating API in [rating.rs](../../native/core/src/techniques/rating.rs) for every input:

```rust
techniques::evaluate_with_fallback(grid, BruteForceSolver::Dlx, true)
```

The API checks uniqueness and obtains a reference solution. The logical registry is searched in ascending project SE weight, then YZF-style base points; the selected deduction is applied only after validation. If the registry cannot find a sound next deduction, an explicitly enabled fallback reveals one cell and the logical search resumes. The reference solution does not supply placements or eliminations to the logical finders.

This distinction is important: DLX was used to establish uniqueness and validate deductions. It is not correct to claim that the program performed no computational search whatsoever. What the result establishes is that **no answer-reveal fallback was used to advance any of the 49,158 logical replays**. Each completed replay reached the unique solution.

The production engine was not modified to conduct the experiment. A temporary benchmark driver read the text file, invoked the existing API, serialized the complete assessment, and independently retrieved the unique reference answer for archival display. We checked all submitted solutions against the input givens and the row, column and box constraints. No puzzle was omitted from the reported denominator.

## 3. Complete-corpus outcome

| Measurement | Result |
|---|---:|
| Inputs | 49,158 |
| Completed replays | 49,158 (100.000%) |
| Completed without fallback placements | 49,158 (100.000%) |
| Puzzles requiring Brute Force fallback | 0 |
| Total Brute Force fallback steps | 0 |
| Total verified deduction steps | 3,291,681 |
| Mean deduction steps per puzzle | 66.96 |
| Minimum / maximum project SE peak | 2.30 / 9.20 |
| Median project SE peak | 2.60 |
| Mean project SE peak (descriptive) | 2.793 |

A complete standard 17-clue puzzle requires 64 new placements. The reported step count also includes candidate eliminations, so the mean of 66.96 steps is not merely a count of filled cells. It describes the actual verified progression through the engine's rating path.

The clean result is meaningful precisely because the fallback remained enabled and separately counted. We did not classify a puzzle as a logical success after silently filling a cell from the reference solution. Nor did we have to disable the fallback to obtain the result.

## 4. SE-style difficulty distribution

The peak rating is the largest project SE-style weight applied during a puzzle's deterministic assessment trace. It is not an independent run of Sudoku Explainer. Similarly, the cumulative SE-style, YZF-style base and HoDoKu-style point totals are calculated by our engine on this same trace, not by those external programs.

| Project SE range | Puzzles | Share |
|---|---:|---:|
| 0.00–1.59 | 0 | 0.000% |
| 1.60–2.49 | 21,905 | 44.560% |
| 2.50–3.49 | 19,703 | 40.081% |
| 3.50–4.49 | 5,572 | 11.335% |
| 4.50–5.49 | 1,316 | 2.677% |
| 5.50–6.99 | 608 | 1.237% |
| 7.00–7.99 | 41 | 0.083% |
| 8.00–8.99 | 10 | 0.020% |
| 9.00–11.99 | 3 | 0.006% |
| 12.00+ (fallback score) | 0 | 0.000% |
| **Total** | **49,158** | **100%** |

The distribution is concentrated at the lower end but has a genuine difficult tail. Exactly 37,375 puzzles (76.030%) received a peak of 2.30 or 2.60; 41,608 (84.641%) scored no more than 3.49. Only 54 (0.110%) scored at least 7.00, and 13 (0.026%) scored at least 8.00.

The empirical rating percentiles are 2.60 (P50), 4.00 (P90), 4.40 (P95), 6.00 (P99), and 7.00 (P99.9), using nearest-rank quantiles. The full histogram at each distinct peak rating is available in [summary.json](results/summary.json).

Several different technique families contribute to this range:

| Highest applied technique (example categories) | Puzzles |
|---|---:|
| Hidden Single | 21,905 |
| Locked Candidates | 15,470 |
| Empty Rectangle | 3,231 |
| Naked Pair | 2,383 |
| Hidden Pair | 1,819 |
| XY-Wing | 1,296 |
| W-Wing | 668 |
| ALS-XZ | 371 |
| Blossom Loop | 21 |
| Whip | 7 |
| Complex AIC | 3 |
| Braid | 3 |

These are counts of the recorded **hardest** technique, not counts of every technique invocation. The archive contains 49 distinct highest-technique IDs across the corpus. This does not imply that the other registered finders were untested or never invoked, nor that every rule variant has been exercised.

### 4.1 Two puzzles with the same seventeen givens

A concrete comparison illustrates the point more clearly than an aggregate difficulty label.

**Source line 2 (SE 2.30; highest technique Hidden Single):**

```
.........
........1
.....2.3.
.....3.2.
..4....5.
..6.1....
.3......6
.7..8...9
52.7.....
```

**Source line 29026 (SE 9.20; highest technique Braid):**

```
.........
.....1..2
.34.5..6.
......53.
..7...4..
2....8...
...34.7..
...7.....
1........
```

The canonical 81-character strings and complete assessments can be inspected in the [low-rating records](results/SE-1.60-2.49/part-001.jsonl) and [highest-rating records](results/SE-9.00-11.99/part-001.jsonl). Both have exactly seventeen givens and unique solutions. Yet their traces differ: line 2 completed in 64 deduction steps, with 18 occurrences of its hardest technique, while line 29026 required 93 steps, including four occurrences of Braid. Both needed zero fallback placements.

The same clue count therefore describes puzzles with radically different logical structures. Information supplied by givens is determined by their interactions, not solely by their number.

### 4.2 The three highest-rated cases

| Original corpus line | Peak SE | Highest technique | Highest-technique uses | Steps | SE sum | YZF base sum | HoDoKu-style sum | Assessment time (ms) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|
| 29026 | 9.20 | Braid | 4 | 93 | 294.90 | 9,102 | 9,636 | 150.292 |
| 30042 | 9.20 | Braid | 2 | 85 | 222.00 | 5,316 | 5,566 | 45.729 |
| 48704 | 9.20 | Braid | 2 | 96 | 236.70 | 5,446 | 5,646 | 56.192 |

All three used no brute-force fallback. Their equal peak scores still conceal differences in cumulative complexity and computational cost, which is precisely why a peak score, step count and cumulative scores are reported separately. Each row corresponds to the original line number in the dataset, not an index assigned after sorting.

## 5. Throughput: measuring actual work, not just completed boards

| Metric | Result |
|---|---:|
| End-to-end batch wall time | 20.823 s |
| Sum of assessment call times | 17.150735 s |
| Puzzles per wall-clock second | 2,360.75 |
| Verified deduction steps per wall-clock second | 158,079.10 |
| Puzzles per assessment second | 2,866.23 |
| Verified deduction steps per assessment second | 191,926.53 |
| Mean assessment latency | 0.348890 ms |
| P50 assessment latency | 0.173781 ms |
| P95 assessment latency | 0.546597 ms |
| P99 assessment latency | 2.713992 ms |
| Maximum assessment latency | 236.893365 ms |

Throughput is calculated explicitly:

```text
puzzles per wall-clock second = 49,158 / 20.823
steps per wall-clock second   = 3,291,681 / 20.823

puzzles per assessment second = 49,158 / 17.150735
steps per assessment second   = 3,291,681 / 17.150735
```

The two denominators are deliberately distinguished. The measured assessment API includes uniqueness checking and the full replay with validation of deductions. The outer batch also includes parsing, a separate exact-answer retrieval for archival output, serialization, and file handling. It excludes compilation, later result grouping and GitHub upload.

One worker processed puzzles sequentially. It is not a multi-core throughput claim. These are observed timings from one cloud-host run, not guaranteed timings on an Android device or results from a controlled hardware-comparison study. A time measurement includes the successful search and any unsuccessful technique searches before the next applicable deduction, and is not a measurement of the isolated cost of one technique.

Tail latency is especially worth preserving. The median lies below 0.2 ms, but the longest assessment took nearly 237 ms. Equal clue counts do not even imply equal computational costs for the same code. Nor is solving speed itself equivalent to human difficulty.

## 6. Interpretation and limitations

The full corpus provides substantial evidence that the present Rust engine can handle the complete 17-clue collection without resorting to the explicit answer-reveal mechanism. The lower-rated majority puts a premium on efficient basic deductions; the rare advanced structures exercise more expensive logical search paths. This is a useful benchmark of both routine work and a limited difficult tail.

However, the full-corpus success should not be confused with universal logical completeness. The [separate research report on five extreme Sudoku puzzles](../../SUDOKU-SOLVER-RESEARCH.md) documents cases where the current logical registry stalls. The fact that both observations are true is instructive: a corpus defined by minimum clue count and a collection selected for extreme logical difficulty are not interchangeable benchmarks.

The present experiment establishes the variation in difficulty *conditional on having exactly seventeen givens*. A more general study of the relationship between clue count and rating would require corpora at multiple clue counts, a clearly defined sampling method, and control for selection bias. It would be incorrect to derive a correlation coefficient from this fixed-clue-count corpus, or to assert from this result alone that clue count never provides any information about difficulty.

The reported grades are also specific to our registry, weights, tie-breaking and replay order. Another logically sound solver can produce a different sequence and peak. The complete set of known minimum-clue equivalence classes does not exhaust the space of advanced candidate states, techniques, variants or other clue counts.

## 7. Raw evidence and audit trail

The archival layout is intentionally both machine-readable and navigable:

- [Original 49,158-puzzle input](puzzles.txt)
- [Original attribution and licensing notice](LICENSE.md)
- [Complete result archive and field definitions](results/README.md)
- [Summary, histogram, environment and SHA-256 manifest](results/summary.json)
- [All 70 technique IDs and scoring weights](results/technique-catalog.json)
- [The three SE 9.20 cases](results/SE-9.00-11.99/part-001.jsonl)

The 104 JSON Lines result files are sorted into SE ranges, with at most 500 records per file. Every record retains the original line ID, the original puzzle string, the verified solution and final grid, evaluation time, and the complete native assessment object. The assessment includes peak and cumulative SE-style scores, EP, ED, base points, HoDoKu-style points, steps, highest technique, tracked family peaks and fallback count. Full per-step proof traces are not included in this particular archive.

The result is independently inspectable at puzzle level, including the rare difficult tail, rather than being reduced to a single marketing percentage. This is how we intend to make claims about our solver: publish the conditions, publish the records, and distinguish the result from what the experiment cannot establish.

## Conclusion

Seventeen givens describe a uniqueness boundary, not a difficulty tier. In this complete corpus, the same clue count yielded project SE-style peak ratings from 2.30 to 9.20. Our unchanged native engine completed all 49,158 puzzles with zero answer-reveal fallback placements, at over 2,360 puzzles and 158,000 verified logical steps per batch second in the tested single-worker environment.

The most useful outcome is not simply a perfect completion percentage. It is a transparent, reproducible baseline against which future technique implementations, scoring changes, and performance optimizations can be evaluated without hiding exceptional puzzles, silently increasing search power, or confusing an exact solver's answer with a documented logical deduction.
