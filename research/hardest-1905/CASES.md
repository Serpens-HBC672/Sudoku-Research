# Sudoku Studio · Rejected Exocet proposals

[Study](RESEARCH.md) · [45-case index](data/rejected-index.csv) · [Full states and conclusions](data/rejections.jsonl) · [Protocol](README.md)

**Observed failure.** In 45 of 721 deliberately selected analyses, an Exocet step proposed at least one elimination of a unique-solution digit. The analyzer returned `WrongStep` **before** applying the finding. No affected case is counted as a normal give-up or a false completed grid.

**Expected behavior.** The searcher should exclude each invalid conclusion, or withhold the finding if its premises are insufficient. Retain the [analyzer’s verification guard](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/Analyzer.cs#L557-L579). The guard detected the problem.

## Reproduction protocol

1. Use [kyoyama-kazusa/Sudoku af01a1a7](https://github.com/kyoyama-kazusa/Sudoku/tree/af01a1a7c35649b0e4a439d3be735c113ea20fd4), assembly 3.5.0.0, and a fresh `Analyzer.Balanced`. Exclude `BruteForceStepSearcher` from the result searchers. Set `IsFullApplying=false` and `RandomizedChoosing=false`. Run whole-puzzle `Analyze` from the givens. Record accepted steps as they happen, including those before an exception.
2. Compare the technique sequence **and** conclusions with `applied` below or in the JSONL. If a changed search order skips the case, restore the original givens and replay the recorded exclusions. All prior steps here are eliminations. Confirm all 81 masks against `wrong.masks` before invoking the searcher. Merely loading `wrong.grid` discards the exclusions.
3. Inspect the proposed step at that state. Compare the entire set of conclusions, without relying on list order. A valid change may return a different step or no step at all. In all cases the unique answer must remain feasible. Use accepted examples with the same label as regression controls, e.g. #447 for Junior Adjacent Target.
4. To check the recorded witness without Studio, run the following from this directory. The first command checks the unique completions independently. The second reconstructs and verifies all rejected states. The third exports a standalone case, including the exact masks, for a maintainer.

```sh
python3 scripts/unique.py
python3 scripts/audit.py
python3 scripts/case.py 258 > /tmp/ss-258.json
```

Coordinates below are one-based. JSON cells are zero-based in row-major order. Bit 0 represents digit 1, bit 8 represents digit 9. Filled cells have mask 0. A crossed-out solution digit is a counterexample whether or not other conclusions in the same step are individually safe.

## 258

**JuniorExocetAdjacentTarget** · 37 cases, 72 false eliminations · [record 1](data/rejections.jsonl#L1) · [CheckAdjacentTarget](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Exocets/ExocetStepSearcher.cs#L1894-L1974)

```text
980700000600090000005004300200300600050006040006070005002007500000100020000000018
```

1. `FrankenSeniorExocet` removes 4 and 7 from r4c3.
2. `JuniorExocetLockedMember` removes 1 from r4c3.
3. The rejected step would remove {4,7} from r4c2, {2,8} from r6c7, and 3 from r6c8.

**Contradiction.** r4c2 has mask 329 ({1,4,7,9}) and must be **4**. r6c7 has mask 387 ({1,2,8,9}) and must be **2**. Both required digits are present immediately before step 3. [Annotated board](figures/rejected.png)

Inspect whether a single empty mirror cell and the opposite target can be synchronized under the actual premises supplied by this path. Capture the target group, base mask and mirror occupancy at the call site.

## 612

**JuniorExocetMirrorSync** · 6 cases, 12 false eliminations · [record 4](data/rejections.jsonl#L4) · [CheckMirrorSync](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Exocets/ExocetStepSearcher.cs#L2733-L2825)

```text
980700000700060500004003070500004002002300040000020900060100000007030010000007008
```

1. `FrankenSeniorExocet` removes 1 from r3c5 and 2 from r8c6.
2. The rejected step would remove {6,8,9} from r8c6 and {1,4} from r1c5.

**Contradiction.** r8c6 has mask 432 ({5,6,8,9}) and must be **6**. r1c5 has mask 25 ({1,4,5}) and must be **1**.

Inspect both calls that collect mirror conclusions, including the cross-line value test and the sets of digits transferred between the two targets.

## 7834

**WeakExocetAdjacentTarget** · 2 cases, 2 false eliminations · [record 19](data/rejections.jsonl#L19) · [CheckWeakAdjacentTarget](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Exocets/ExocetStepSearcher.cs#L3146-L3191)

```text
980700600750000090006000000400030200060004001008600000007900050000020004000001300
```

1. `WeakExocet` removes 8 from r2c4.
2. The rejected step would remove {1,4} from r2c4.

**Contradiction.** r2c4 has mask 15 ({1,2,3,4}) and must be **4**.

Inspect how the mirror contribution to the allowed mask changes when either mirror already holds a value. #16744 is a second witness for this label.

## What the evidence can establish

The links identify places to instrument in the pinned source. The records contain step types, conclusions and full candidate states, but do not expose every internal choice of base, target or mirror. They establish the false conclusions at the recorded positions. They cannot by themselves distinguish a shared upstream premise error from separate implementation errors. Any claim about a newer revision requires a fresh run.
