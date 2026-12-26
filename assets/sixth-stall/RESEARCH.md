# Six Extreme Sudoku Puzzles and the 42nd Elimination

**Sudoku-Research · A follow-up to the [five-puzzle study](../../SUDOKU-SOLVER-RESEARCH.md) · 26 December 2026**

How much progress can a solver make without writing a single digit? On our sixth extreme puzzle, the native Rust engine took 22 steps and HoDoKu took 30. Both removed exactly the same 41 candidates. All 61 empty cells stayed empty.

We froze that position and asked a narrower question. **Can we prove even one more elimination, and would that be enough to get moving again?** We found eight by allowing one extra split inside a contradiction test. Given any one of the eight, Rust still stalled without placing a digit. Three well-chosen exclusions sufficed for a complete solve. Given all eight together, the unchanged engine completed the puzzle in 98 further steps.

That last run was an assisted experiment. The eight eliminations came from a separate program. They are the most important distinction in interpreting the result.

## 1. A sixth case outside the benchmark

The maintainer spotted this grid in an illustration during a conversation about Sudoku history. Its mirrored clues caught the eye first. Its original setter and publication history remain unknown. “Sixth” counts cases in this research series. We make no priority claim.

```text
1.. ... 9..
.3. ..7 .4.
..5 ... ..2

... ..6 .7.
... .1. ...
.4. 3.8 ...

9.. ... ..5
.7. 8.. .3.
..2 ... 1..
```

```text
100000900030007040005000002000006070000010000040308000900000005070800030002000100
```

The **positions** of the givens reflect across the main diagonal. The digits resist a single relabeling. The 3 at r2c2 would have to map to itself, while the 3 at r6c4 would have to map to the 6 at r4c6. That rules out a direct symmetry deduction based on this reflection.

The puzzle has a unique solution. Removing any one of its 20 givens leaves at least two solutions, so it is minimal. None of the [57 benchmark inputs](../../fixtures/benchmark.txt) has exactly 20 givens. Clue count alone rules out equivalence under digit permutations, legal row and column permutations, and transposition. We left the benchmark and its historical results intact.

## 2. Where the solvers stopped

A candidate is one possible digit in one empty cell. The starting count is 255. A step can remove several candidates. We exclude terminal failure messages from step counts and disable answer reveals throughout the unaided runs.

| Engine and configuration | Steps | Removed | Remaining | Digits placed |
| --- | ---: | ---: | ---: | ---: |
| Rust, catalog order | 22 | 41 | 214 | 0 |
| Rust, descending registry weight | 24 | 41 | 214 | 0 |
| HoDoKu 2.3.0, default logical settings | 4 | 10 | 245 | 0 |
| HoDoKu, expanded techniques, with or without templates | 4 | 10 | 245 | 0 |
| HoDoKu, default plus ALS in tabling chains | 30 | 41 | 214 | 0 |
| HoDoKu, expanded with templates and ALS, including the deeper run | 30 | 41 | 214 | 0 |
| Sudoku Studio 3.4.2, Balanced and AllIn | 15 each | 41 | 214 | 0 |
| Sudoku Studio 3.5.0 source, Balanced and AllIn | 11 each | 41 | 214 | 0 |

**Evidence boundary.** We reproduced the Rust and HoDoKu runs directly. Both Rust orders and all three HoDoKu runs reaching 214 matched [every cell](stall.txt). The Studio rows come from the separate Dots experiment supplied by the maintainer. That experiment reported identical masks across Studio versions. We did not have its raw masks for a cross-engine comparison. The maintainer also reported stalls in YZF and SudokuWiki. We have no versioned traces for those two and assign them no candidate counts.

### Rust took two routes

We used [the native core at 0e91b5d](https://github.com/Serpens-HBC672/Sudoku-Research/commit/0e91b5d15b0a0b49af0914868ee0f0e9344cd0b1) and the two lists returned by `android_catalog()`. Both contain 76 logical keys. These are explicit replay orders, independent of any player's saved preferences. At each step we took the first result of `search(board, order, false)`. The engine checks uniqueness and rejects inconsistent entries or exclusions. No reveal operation appears in the lists.

| Catalog route | Steps | Weight route | Steps |
| --- | ---: | --- | ---: |
| Hidden Pair | 2 | Dynamic Chain | 22 |
| Complex AIC | 6 | MSLS | 2 |
| Dynamic Chain | 11 | | |
| Jellyfish | 1 | | |
| ALS-XZ | 1 | | |
| SK Loop | 1 | | |

On the first route ALS-XZ alone cut the count from 230 to 217. On the second, the two MSLS steps took it from 233 to 217 and then to 214. [The replay log](replay.txt) records every step. Counting technique invocations would obscure how much work one invocation did.

### HoDoKu exposed a consequential setting

We called the Java engine in [PseudoFish's HoDoKu 2.3.0 release](https://github.com/PseudoFish/Hodoku/releases/tag/2.3.0). At defaults, two Hidden Pairs eliminated 6 and 8 from r1c3, r3c1, r1c9 and r3c7. Two Forcing Net Verity steps removed 4 from r8c5 and r8c6. HoDoKu returned `GIVE_UP` at [245 candidates](default.txt). Enabling more named techniques, even including templates, left that position unchanged.

Changing just `setAllowAlsInTablingChains(true)` let chains use almost locked sets (ALS). The solver reached 214 with two Hidden Pairs, 19 Grouped Discontinuous Nice Loops, eight Forcing Chain Contradictions and a Jellyfish. With the expanded list and templates, eight Kraken Fish Type 2 steps took the place of the eight contradictions. The final masks matched again. Increasing lookahead from 4 to 20, table length from 1,000 to 5,000, allowing ALS overlap and increasing Kraken fish type from 1 to 2 still ended in `GIVE_UP`.

### Studio spent longer looking

The supplied [3.4.2](https://github.com/kyoyama-kazusa/Sudoku/releases/tag/v3.4.2) runs took about 40.4 s in Balanced and 112.1 s in AllIn. The [3.5.0 source build at af01a1a](https://github.com/kyoyama-kazusa/Sudoku/commit/af01a1a7c35649b0e4a439d3be735c113ea20fd4) took 18.38 s and 152.10 s respectively. All four returned `AnalyzerGiveUp`. Starting the newer build directly from the older build's stalled position produced zero steps in either profile. These are individual observations under different builds and runtimes. They cannot establish a speed ranking.

## 3. A proof beyond the recorded stall

The 214 candidates are spread over four bivalue cells, 27 cells with three candidates, 25 with four and five with five. There is no single. What if we temporarily place one candidate and propagate every naked and hidden single it forces?

We tried all 214 choices. **None led directly to a contradiction.** We then allowed exactly one more cell to branch. For each first choice, we tried each remaining unsolved cell in row-major order until we found one whose every value failed under singles alone. A branch fails if a cell runs out of candidates or a digit loses its last position in a row, column or box. There is no third assumption. Every test starts from the same frozen position.

### One possible 42nd elimination

Assume **r4c2 = 2**. Column 1 now requires r2c1 = 2. Column 2 requires r7c2 = 1, and row 8 requires r8c6 = 1. The candidates at r2c5 have narrowed from {2,5,9} to {5,9}.

| Case | First consequences | Contradiction after singles |
| --- | --- | --- |
| r2c5 = 5 | r1c8 = 5, r8c1 = 5, r6c7 = 5 | r7c6 has no candidate left |
| r2c5 = 9 | r3c2 = 9, r5c2 = 5, r8c9 = 9 | Row 9 has nowhere for 4 |

Both values fail. Therefore **r4c2 ≠ 2**. The [full branch traces](proof.txt) include every intermediate placement. A small branching depth can still mean a long pencil-and-paper proof.

### Eight independent exclusions

Each row gives the first cell split that refutes the assumption. The other seven exclusions are unavailable while testing it.

| Assumption refuted | Exhaustive second split | Further Rust steps if only this candidate is removed | Remaining |
| --- | --- | ---: | ---: |
| r1c5 = 4 | r7c3 ∈ {3,4,8} | 0 | 213 |
| r3c5 = 4 | r8c1 ∈ {4,5,6} | 0 | 213 |
| r4c2 = 2 | r2c5 ∈ {5,9} | 0 | 213 |
| r4c9 = 1 | r9c2 ∈ {5,6,8} | 1 | 212 |
| r6c3 = 1 | r9c2 ∈ {5,6,8} | 1 | 212 |
| r6c8 = 2 | r8c5 ∈ {5,9} | 0 | 213 |
| r8c3 = 6 | r2c5 ∈ {2,5,9} | 4 | 209 |
| r8c6 = 9 | r7c8 ∈ {2,6,8} | 0 | 213 |

The [independent checker](splits.py) represents the four Sudoku constraint families as 324 exact-one constraints. Propagation only selects the sole remaining witness of a constraint and removes conflicting candidates. The checker reads the candidate grid and has no access to the solution. Its conclusions are conditional on that grid. We separately checked the solution survived the original eliminations.

## 4. What changed when we gave the deductions back?

We handed Rust the same original givens and the exclusions accumulated so far. We changed no finder. Every continuation used catalog order and started from a fresh copy of the same snapshot.

In eight separate trials, we removed one proved candidate at a time from the 214-candidate position. Even the most productive choice, removing 6 from r8c3, left all 61 cells empty. In the ninth trial we applied all eight exclusions together. Starting at 206, Rust found a Finned Swordfish, then three Dynamic Chains and an ALS-XZ. **The first placement came only on continuation step 30**, a Naked Single. Step 98 completed the unique solution.

### How many did Rust need?

We then tried all 28 pairs. None led to a solution. Of the 56 triples, exactly three succeeded.

| External exclusions | Further Rust steps to completion |
| --- | ---: |
| r4c2 ≠ 2, r6c8 ≠ 2, **r8c3 ≠ 6** | 106 |
| r4c9 ≠ 1, **r8c3 ≠ 6**, r8c6 ≠ 9 | 134 |
| r6c3 ≠ 1, **r8c3 ≠ 6**, r8c6 ≠ 9 | 134 |

**Three is the minimum among these eight exclusions for this particular replay order.** Every successful triple contains the deletion that made the most progress alone. That makes r8c3 a promising place to look for a shorter proof. Other exclusions, different orders or a different solver may admit a smaller intervention.

The first row also gives a concrete challenge. Can one argument explain why r4c2 and r6c8 both lose 2, and why r8c3 loses 6? Those three conclusions would suffice to hand the rest of the puzzle back to the existing engine.

## 5. Comparing the routes to 214

### Beyond completion rates: evaluating deductive efficiency

**How many separate chain arguments does one solver need to establish what another can explain with a single pattern?** A completion rate cannot answer that question. Every unaided run here left 61 empty cells, yet the traces differ even when the final candidates agree.

For runs that went from 255 to 214 candidates without placing a digit, divide 41 by the number of reported steps. This measures how many eliminations the solver presented together on average. We exclude the assisted continuations and HoDoKu's earlier stop at 245.

| Unaided route | Steps | Eliminations per step | Evidence for the endpoint |
| --- | ---: | ---: | --- |
| Sudoku Studio 3.5.0, either profile | 11 | 3.73 | Reported count |
| Sudoku Studio 3.4.2, either profile | 15 | 2.73 | Reported count |
| Rust, catalog order | 22 | 1.86 | Matched all 81 cells |
| Rust, descending registry weight | 24 | 1.71 | Matched all 81 cells |
| HoDoKu 2.3.0, three runs with ALS in tabling chains | 30 | 1.37 | Matched all 81 cells |

Rust's catalog route used eight fewer steps than HoDoKu's 30-step route. Studio 3.5.0 reported half as many steps as Rust's catalog route. We would need Studio's masks to establish that it removed the same 41 candidates. With a fixed numerator, the average simply restates the step count. Neither measure tells us how long a proof took to find or how easy it was to follow.

The clearest caution comes from [Rust's own traces](replay.txt). In weight order, each of the first 22 Dynamic Chains removed one candidate. Two MSLS steps then removed 16 and 3. In catalog order, a single ALS-XZ removed 13. Both orders had access to the same 76 techniques. Changing which proof the engine accepted first changed the opportunities available later.

A run of single-elimination chains can point to a missing structural technique or an unsupported variant. It can also arise because earlier moves broke up the pattern, or because one engine reports several consequences of a proof separately. To distinguish these explanations, give both engines the same intermediate candidate grid and ask for every consequence of the proposed pattern before applying any move.

### Reputation, historical legacy, and empirical evidence

HoDoKu's published techniques helped shape this project's [own scoring references](../../THIRD_PARTY_NOTICES.md). That influence deserves credit. Whether HoDoKu can take a particular position further is a question we can test. On this grid, changing one setting moved its stopping point from 245 to 214 candidates. A review that omitted that setting could easily understate HoDoKu's reach.

The same standard applies to AI-assisted reviews. A claim that either solver is stronger should identify the versions, puzzles, settings and observed differences that support it. If the reviewer has only read a technique list, the reader should know that. Familiarity with a project's name cannot establish what its current implementation will find.

### The maintainer's assessment and future research direction

**The maintainer's assessment** is that Sudoku-Research has surpassed HoDoKu in overall logical solving strength and still trails Sudoku Studio. Studio is therefore the project's main reference for further improvements. The shorter Rust route relative to HoDoKu and the shorter reported Studio route are consistent with that assessment on this puzzle. A general ranking remains an open empirical question.

The next comparison should start with Studio's 11 steps. At each step, save the incoming candidates, the proof and its eliminations. Replay that position in Rust and HoDoKu. Can each engine find the same structure, recover the same eliminations through several proofs, or make a different deduction? Repeat across a varied corpus, publishing cases where each solver leads. For the project, the most useful result would be a specific pattern that Rust repeatedly misses and a test case that demonstrates why.

## 6. What can one puzzle tell us about human logic?

The puzzle also illustrates why a solver's failure cannot establish a limit on human reasoning. A person can check the two branches above. A person might reasonably decline to call an automated scan of 214 starting assumptions and their possible follow-up splits a human solving technique. Both observations can hold at once. The proof is valid, and the cost of discovering it deserves a separate accounting.

Our [earlier study](../../SUDOKU-SOLVER-RESEARCH.md) questioned what an older engine allowed inside a forcing chain. Here we deliberately grant an extra split, publish its bounds and keep it outside the registered repertoire. The unaided stall remains reproducible. So does a way past it.

**Can someone find a shorter argument at the same position?** A useful submission would identify the candidate, show the premises on [this exact grid](stall.txt), and state which inferences are allowed inside each branch. A direct pattern that explains several of the eight exclusions together would be especially interesting.

## Reproduction

Use this report's files with the native core at the commit above. Run from the repository root on Linux with Rust 1.88, Python 3.10+ and JDK 21. In the snapshots, `=d` marks a given and each other token lists the live candidates in one cell.

```sh
cd assets/sixth-stall
python3 splits.py > /tmp/six-proof.txt
diff -u proof.txt /tmp/six-proof.txt
cd ../../native
cargo build --locked -p sudoku-core
rustc --edition 2021 ../assets/sixth-stall/replay.rs \
  --extern sudoku_core=target/debug/libsudoku_core.rlib \
  -L dependency=target/debug/deps -o /tmp/six-replay
/tmp/six-replay > /tmp/six-replay.txt
diff -u ../assets/sixth-stall/replay.txt /tmp/six-replay.txt
```

[The Rust driver](replay.rs) verifies uniqueness, removes each given separately to check minimality, checks both stalled grids against the snapshot and verifies solution consistency after every deduction. It takes the eight externally proved exclusions as explicit inputs to the continuation trials.

For the [subset experiment](subsets.txt), run the following from the same `native` directory. The driver stops after testing every combination at the first successful size. The rightmost bit of each printed mask represents the first exclusion in the eight-row table above, and the leftmost bit represents the last.

```sh
cargo build --locked --release -p sudoku-core
rustc -O -C lto -C panic=abort --edition 2021 ../assets/sixth-stall/replay.rs \
  --extern sudoku_core=target/release/libsudoku_core.rlib \
  -L dependency=target/release/deps -o /tmp/six-subsets
/tmp/six-subsets --subsets > /tmp/six-subsets.txt
diff -u ../assets/sixth-stall/subsets.txt /tmp/six-subsets.txt
```

Return to the repository root. For the [Java driver](Probe.java), put the release JAR outside the repository. The tested file's SHA-256 is `a6178f3317b09ecc21485b5dfbbfcfd8facbe3a5512e8243ba32d457608c0976`. The driver marks the independently checked puzzle as valid, calls `getHint` and `doStep`, disables Brute Force and excludes the terminal message from the count. Use a fresh temporary directory for settings.

```sh
cd assets/sixth-stall
jar=/absolute/path/to/Hodoku.jar
out=$(mktemp -d)
javac -cp "$jar" -d "$out" Probe.java
for opts in '' 'all' 'all templates' 'als' 'all templates als' \
  'all templates als look table overlap kraken'
do
  java -Djava.awt.headless=true -Djava.io.tmpdir="$out" -cp "$out:$jar" Probe $opts
done
```
