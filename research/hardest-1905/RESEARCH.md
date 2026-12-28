# 16,037 Logical Stalls — How Far Can Modern Sudoku Solvers Go?

*A Large-Scale Empirical Study of Logical Solving, Deductive Stalls, and Cross-Engine Correctness*

**Sudoku-Research · 27 December 2026** · [Discussion](#7-discussion) · [Data and reproduction](README.md) · [721 paired cases](data/comparison.csv) · [45 rejected steps](CASES.md) · [56 shared opening stalls](data/shared-zero.csv)

## Abstract

On 48,635 extreme Sudoku puzzles, Sudoku-Research completed **32,598 by logical deduction alone (67.03%)**. On the other 16,037 puzzles it exhausted its configured repertoire at least once. The clearest dividing line was the first placement. In 15,128 of those 16,037 stalls, the engine had yet to fill a single cell. In 3,311 it had yet to make even one elimination.

We then selected all 721 puzzles on which the Rust engine needed three to five explicit answer reveals. HoDoKu 2.3.0 gave up on all 721 under both tested configurations. Sudoku Studio 3.5.0 Balanced solved 27, including 12 on which neither of the other engines could start. Studio gave up normally on 218, rejected a proposed step on 45, and reached a time limit on 431. **Only 56 puzzles demonstrably stopped all three engines at the initial position.** The time limits leave much of the comparison open.

The most actionable result concerns correctness. We reconstructed the candidate state before each of Studio’s 45 rejected steps. Across three Exocet variants, **86 proposed eliminations would have removed a digit required by the unique solution**. Studio caught them before application. We publish the prior steps, masks, rejected conclusions, and independent solution checks so that each claim can be tested separately.

## 1. What does it mean to stall?

Consider three puzzles with exactly the same outcome under two engines. On **#33**, **#447** and **#258**, neither Rust nor HoDoKu found an opening deduction. Studio also gave up immediately on #33. It solved #447 in 90 steps. On #258 it made two deductions and rejected its third. Calling all three puzzles “unsolved” would bury both a successful alternative path and a reproducible correctness problem.

We asked three questions.

1. When the Rust engine needs outside help, how far has it advanced, and does it soon need help again?
2. When two engines both stop, do they leave the same information on the board?
3. When a third engine proposes a new deduction, can we check it independently?

A **logical stall** is a search call returning no move under a fixed list of techniques, order, and internal limits, with empty cells remaining. The title counts *puzzles with at least one stall*. The number of stall events was higher. A **zero-step stall** requires a completed search that found no opening deduction. A timeout with no reported steps does not qualify.

### Who did the work, and how did we check it?

AI assistants are the primary tools we use to migrate solving techniques and conduct computational research. Under the maintainer’s direction, [Codex and Dots](../../ACKNOWLEDGEMENTS.md) have carried out much of the implementation, code review and testing. This includes [adapting techniques from Sudoku Studio to Rust](https://github.com/Serpens-HBC672/Sudoku-Research/commit/cd8dbbe2fded5c6029f9d3736adec8989bb6441b). For this study, Codex ran the Rust and HoDoKu comparisons and analyzed the combined records. Dots ran Studio and supplied its measurements and rejection snapshots. The named solver programs produced the moves.

That reliance on AI is why we care about the distinction between an explanation that sounds convincing and a deduction someone else can check. Our [earlier account of AI-generated Sudoku software](../../SUDOKU-SOLVER-RESEARCH.md#9-why-this-matters-for-ai-generated-sudoku-software) described the maintainer’s objection to accepting a model’s technical claims on trust. Here we put one of our own claims about solver strength to a test that could contradict it.

### Corpus and identification

[Set 5](../../assets/tdoku/README.md) comes from Tdoku’s May 2019 Enjoy Sudoku forum collection. “SE 11+” is the [upstream selection label](https://github.com/t-dillon/tdoku/blob/af426180dc53aef89b82868e7b3fdfcf42165654/benchmarks/README.md#datasets). We did not independently rerate the input with Sudoku Explainer. The original filter contained 48,766 puzzles. The repository kept 131 shared puzzles in the smaller June 2011 collection (set 6), leaving **48,635** here. Results throughout use this reduced set.

Unless explicitly qualified, **#ID** means the one-based record in [set 5 at the experiment commit](https://github.com/Serpens-HBC672/Sudoku-Research/blob/d3b621523fb42c4c60249c01f9e4e213bab5b660/assets/tdoku/data/puzzles5_forum_hardest_1905_11%2B%20%28SE%2011%2B%29). We matched all 81 cells, normalizing dots and zeros. Equivalent puzzles under digit permutations or Sudoku symmetries can still occur. These are counts on a curated collection. They do not estimate the frequency of such structures in randomly generated Sudoku.

### One path, two measurements

The [Rust replay](../../native/core/examples/research.rs) uses all 76 logical families in registry order. At each step it applies the first available finding. A single finding can remove several candidates. If the scan returns nothing, a separate request to [the reveal routine](../../native/core/src/techniques/mod.rs#L831) fills **one** cell from the verified answer. It selects a cell with the fewest live candidates, breaking ties in row-major order. Ordinary search resumes immediately.

Tdoku establishes uniqueness before the replay. The search API also validates the board against a reference answer. Each applied state must preserve the givens, agree with the solution at every filled cell, and retain every unfilled cell’s solution digit. Here “pure logic” describes **how moves were selected**. The engine can use an answer for validation. A reveal explicitly uses it for a placement. Preserving the answer is necessary for soundness but cannot prove a rule valid on every board.

We count actual `bruteForce` entries. The internal SE-style peak of 12.00 agreed with the presence of a reveal in every record. It cannot distinguish one reveal from five. The first reveal’s input is the logical stopping state. On all 375 set 6 controls, a separate pure replay reproduced the prefix technique sequence and, when stalled, the endpoint grid and candidate masks. We also matched the independent local pure replay to the 721 selected set 5 prefixes.

## 2. The opening is where most paths break

| Reveals per puzzle | Puzzles | Reveal events |
|---:|---:|---:|
| 0 | 32,598 | 0 |
| 1 | 11,710 | 11,710 |
| 2 | 3,606 | 7,212 |
| 3 | 623 | 1,869 |
| 4 | 85 | 340 |
| 5 | 13 | 65 |
| **Total** | **48,635** | **21,196** |

All boards completed with fallback enabled. Of **4,730,860 steps**, 4,709,664 were logical and 21,196 were reveals. Reveals account for just **0.448% of steps**, yet **32.97% of puzzles** needed at least one. Long sequences of ordinary moves after a breakthrough make the step fraction a poor proxy for unaided solving ability.

![First-stall states among the 16,037 affected puzzles. 3,311 zero steps, 11,817 eliminations only and 909 with a placement.](figures/first-stall.png)

The median stalled path had taken **two logical steps** before the first reveal. The longest prefix had 33. A solver may considerably reduce the search space without placing a digit, so we distinguish 11,817 elimination-only prefixes from 3,311 entirely inactive ones. Taken together, these two groups account for **94.33% of stalled puzzles**. Only 909 had progressed to a placement.

### Repeated stalls also cluster early

In 1,012 puzzles at least two reveals occurred back to back. In 40 the longest run was three. We examined the *last* reveal in the 721 puzzles requiring at least three. In **673 of 721 (93.34%)** it occurred by step 20. The median position was step 10, followed by a median of 86 logical steps across those 721 paths. Step positions include the reveals themselves.

![Histogram of last reveal positions for the 721 difficult paths. Most fall in the first twenty steps.](figures/last-reveal.png)

**#20418** illustrates what the histogram hides. Rust revealed cells at steps 1 and 2, then used ALS-XZ, two Dynamic Chains, Locked Candidates, and five more Dynamic Chains. It still needed reveals at steps 12, 13 and 14. The first logical placement was a Hidden Single at step 15. The remaining 85 steps after the last reveal completed the puzzle. Studio reported six accepted steps before cancellation, so its eventual result is unknown.

```text
980700600
500080070
007004000
300002000
020010006
005800040
050008100
009500060
000090003
```

This concentration suggests a concrete experiment. Evaluate a new technique on the archived first-stall masks, then replay from the givens with the technique enabled. The first test measures whether it can break a specific impasse. The second catches changes in path selection, including regressions on previously solved puzzles.

### Famous puzzles as controls

We replayed four familiar [benchmark fixtures](../../fixtures/benchmark.txt) with the same driver. Set 6 was a separate complete run of 375 puzzles selected historically for backtracking difficulty. Its pure completion rate was 270/375 (72%). The examples below are outside the set 5 denominator except for #20418.

| Source | Puzzle | Steps including reveals | Reveals |
|---|---|---:|---:|
| Fixture 23 | Platinum Blonde | 98 | 0 |
| Fixture 24 | AI Escargot | 93 | 1 |
| Fixture 21 | Easter Monster | 103 | 1 |
| Fixture 22 | Golden Nugget | 95 | 2 |
| Set 6, #111 | No opening move | 102 | 2 |
| Set 6, #334 | Reveals at 2, 5, 11 and 20 | 118 | 4 |
| Set 5, #20418 | Two consecutive reveals, then three | 99 | 5 |

Familiarity is a poor sampling strategy for testing the upper tail. The four named puzzles together took four reveals. Set 6 #334 took four on its own. This is a property of the specified policy. A different first revealed cell could change every subsequent deduction. The counts give neither a minimum number of guesses nor a ranking of human difficulty.

## 3. Which techniques appeared before help arrived?

We counted a family once per puzzle in each coverage column. “Before help” includes the entire path for every pure solve. The first column counts all step occurrences, including repeated uses after reveals.

| Family | All steps | Any point, puzzles | Before help, puzzles | Among 32,598 pure solves |
|---|---:|---:|---:|---:|
| Dynamic Chain | 352,206 | 40,094 | 32,399 | 25,080 |
| AIC | 187,985 | 37,594 | 24,444 | 24,261 |
| Blossom Loop | 177,636 | 33,340 | 20,565 | 20,475 |
| Grouped AIC | 96,888 | 32,189 | 20,706 | 20,515 |
| Junior Exocet | 66,793 | 34,048 | 33,903 | 27,877 |
| Whip | 34,645 | 19,242 | 11,122 | 10,861 |
| g-Whip | 9,464 | 7,033 | 3,728 | 3,690 |
| MSLS | 5,047 | 4,899 | 4,894 | 4,204 |
| SK Loop | 938 | 938 | 938 | 440 |
| Braid / g-Braid | 0 | 0 | 0 | 0 |

**Timing within a path changes the interpretation.** Junior Exocet appeared in 85.52% of pure solves. Only 145 of its 34,048 puzzle appearances began after help. Blossom Loop first appeared after help on **12,775** puzzles. These differences are consistent with distinct roles in opening and follow-through, although registry order can also produce them.

The engine selected 67 of 76 logical families. No step used Braid or g-Braid. A zero count cannot distinguish an unavailable pattern from an earlier competing rule, a search limit, or an implementation problem. An ablation with fixed inputs and budgets would be needed to measure indispensable contributions. [All selected keys](data/techniques.csv)

## 4. A matched challenge for three engines

We chose every set 5 puzzle with three, four or five Rust reveals. The 623, 85 and 13 records form **one 721-case cohort**. All three engines started from the original givens. The selection deliberately targets Rust’s difficult paths. Neither Rust’s zero pure completions here nor any cross-engine rate below can be extrapolated to all 48,635 puzzles.

### HoDoKu 2.3.0

We ran the PseudoFish 2.3.0 JAR under OpenJDK 21, first with default step switches, then enabling every listed solver step except `BRUTE_FORCE` and `INCOMPLETE`. Both runs excluded those two entries. Expanded settings included templates, with existing search limits intact. Both profiles returned `GIVE_UP` on all 721 puzzles. Neither placed a digit. Each logged four “Too many candidates” warnings in the tabling solver. The warnings deserve investigation, but the terminal boards all retained the unique solution.

| First stopping state | Rust | HoDoKu default | HoDoKu expanded |
|---|---:|---:|---:|
| No deduction | 213 | 422 | 420 |
| Eliminations only | 505 | 299 | 301 |
| At least one placement | 3 | 0 | 0 |
| Accepted steps through stop | 1,205 | 413 | 416 |

The three cases with Rust placements were #40697, #41966 and #46060. A longer path alone does not establish greater progress. We compared the 81 cell domains, treating each filled cell as a singleton. Strict containment means every domain is a subset of its counterpart and at least one is smaller.

| Relation at the two stops | Against default | Against expanded |
|---|---:|---:|
| Rust strictly narrower | 380 | 377 |
| Identical | 341 | 340 |
| HoDoKu strictly narrower | 0 | 1 |
| Incomparable | 0 | 3 |

On this challenge, Rust more frequently reached a strictly stronger candidate state. The exceptions identify a specific gap. On **#29187**, expanded HoDoKu removed 4 from r2c7, leaving 227 candidates to Rust’s 228. On **#5924, #26766 and #42576**, candidate totals matched but the identities differed. All four expanded traces used `TEMPLATE_DEL`. The latter three cases would disappear in a comparison of counts alone. [Per-cell masks and traces](data/hodoku-expanded.tsv)

### Sudoku Studio 3.5.0

The Studio experiment used [upstream source at af01a1a7](https://github.com/kyoyama-kazusa/Sudoku/tree/af01a1a7c35649b0e4a439d3be735c113ea20fd4), Balanced with explicit Brute Force excluded. It requested cooperative cancellation at 20 seconds and used a process watchdog at 35 seconds. The 708 three- and four-reveal cases and the 13 five-reveal cases used the same protocol. We matched the two batches to Rust by ID and givens. A preliminary 20-case pilot had different sampling and is excluded.

| Rust reveals | Studio solved | Natural give-up | Rejected step | Cooperative cancellation | Watchdog | Total |
|---|---:|---:|---:|---:|---:|---:|
| 3 | 22 | 196 | 42 | 305 | 58 | 623 |
| 4 | 4 | 19 | 2 | 46 | 14 | 85 |
| 5 | 1 | 3 | 1 | 6 | 2 | 13 |
| **Total** | **27** | **218** | **45** | **357** | **74** | **721** |

The 27 completions establish what Studio achieved within the protocol. **431 attempts (59.78%) were time-limited.** No reliable unrestricted solve rate or overall ranking follows. The 74 watchdog terminations returned no trace. The other 647 records contain 4,233 accepted steps, including 1,587 on cooperatively cancelled paths. The original experiment checked all returned applied conclusions and complete solutions against independent answers. It found no false applied conclusion. Our archive contains technique sequences for these paths and conclusion-level records for the rejected cases.

### What can we actually call a shared stall?

All 213 puzzles with no Rust opening also had no HoDoKu opening under either profile. Studio’s results split that group sharply.

![Of the 213 shared opening stalls, Studio solved 12, progressed then gave up on 14, immediately gave up on 56, rejected 24 steps and hit time limits on 107.](figures/opening.png)

Across all 721, the **218 natural Studio give-ups** are confirmed three-engine stalls at some point, potentially on different boards. Of Studio’s 63 natural zero-step stops, **56** also stopped the other engines at the opening. The remaining seven allowed Rust to move. Conversely, Studio solved 12 of the 213 shared Rust and HoDoKu opening stalls. Cancellation after zero accepted steps (48 cases across the cohort) is not evidence that the opening search finished. [56 common opening cases](data/shared-zero.csv)

The five-reveal group shows why those distinctions matter. **#31552** took five Rust reveals yet Studio completed it in 96 steps. Of the three five-reveal puzzles where neither Rust nor HoDoKu could start, Studio rejected step three on #258, reached cancellation after six steps on #20418 and gave up after one accepted step on #23004. **None of those three was a confirmed three-way zero-step stall.**

## 5. When an apparent breakthrough is unsafe

Studio stopped 45 analyses after detecting a proposed step inconsistent with the solution. We validated the specific proposals against the archived states. The three labels identify reporting paths. They may share underlying causes.

| Studio technique ID | Rejected steps | Eliminations of solution digits | Example |
|---|---:|---:|---|
| `JuniorExocetAdjacentTarget` | 37 | 72 | [#258](CASES.md#258) |
| `JuniorExocetMirrorSync` | 6 | 12 | [#612](CASES.md#612) |
| `WeakExocetAdjacentTarget` | 2 | 2 | [#7834](CASES.md#7834) |
| **Total** | **45** | **86** | [Index](data/rejected-index.csv) |

An independent exact-cover enumeration confirmed the recorded unique solution on **all 721** inputs. For each of the 45 rejections we reconstructed initial pencil marks from the givens and replayed every preceding accepted conclusion. All 183 prior eliminations across 103 steps reproduced the recorded masks exactly. Each of the 45 positions still supported its unique solution. We then checked each of the 223 proposed eliminations against that solution. **86 contradicted it.** This distinguishes a false proposed elimination from an earlier loss of the solution.

![Set 5 puzzle 258 with all live candidates immediately before the rejected step. Red marks the solution digits 4 at r4c2 and 2 at r6c7.](figures/rejected.png)

On **#258**, Studio’s first two steps removed 4, 7 and 1 from r4c3. The next step proposed five deletions elsewhere. Two of them would erase the only completion’s r4c2 = 4 and r6c7 = 2. The analyzer rejected the whole finding. The solution remained intact.

This is evidence about specific states in one build. The same three technique labels also occur on accepted paths. We have established neither that the rules are universally invalid nor that the searcher contains three distinct bugs. The [case dossier](CASES.md) includes the exact inputs, upstream source locations, and expected behavior for triage.

## 6. Scope, performance and next tests

The [Rust matrix](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/51994990103) used 20 shards and finished in 15 min 54 s wall time. Per-puzzle intervals sum to 14,729.74 s, with median 285.26 ms and P95 570.25 ms. Timing includes move validation and excludes the initial uniqueness check. On the 721-case subset, these complete Rust paths took 273.87 s in aggregate.

In a separate local comparison **to first stop**, Rust took 47.37 s in aggregate, HoDoKu default 58.41 s and expanded 253.87 s. The runs shared CPU resources, and JVM warm-up, concurrency and validation costs differed. Studio used eight processes on another host, with 1,752.43 s elapsed over two batches and partially capped intervals. These figures describe the cost of collecting evidence. They cannot isolate the speed of a language or backend.

Three experiments now have concrete starting points.

- **Opening coverage.** Test new rules on the 56 confirmed shared opening stalls, with #447 as a positive control for an alternative opening and completion.
- **Independent eliminations.** Compare template support on the four HoDoKu exceptions. Require exact cell-digit agreement, especially when totals match.
- **Safety.** Revisit the 45 preserved snapshots after a change to Exocet logic. Reject any proposal removing a required digit, then check whether valid eliminations survive on control cases. Replaying only the givens may bypass the original state.

## 7. Discussion

### Reputation Is Not a Benchmark

If we judged HoDoKu and Sudoku-Research by the number of puzzles they solved in the matched challenge, we would report a tie at zero. That verdict would discard almost everything we learned from running them.

**Sudoku-Research showed stronger deductive reach than HoDoKu 2.3.0 on this cohort under both tested profiles.** Against expanded HoDoKu the strict containment count was 377 to 1, with 340 identical endpoints and three incomparable pairs. Even after we selected puzzles on which Rust repeatedly needed help, it could make an opening move on 207 boards where expanded HoDoKu found none. The reverse count was zero.

Our [earlier study](../../assets/sixth-stall/RESEARCH.md#the-maintainers-assessment-and-future-research-direction) recorded the maintainer’s view that Sudoku-Research had overtaken HoDoKu in logical solving strength and was still pursuing Sudoku Studio. The evidence here supports the first part for candidate reduction on these 721 puzzles. The selection leaves a conspicuous blind spot. A puzzle that HoDoKu solves and Rust finishes with just one or two reveals could never enter this comparison. A broader ranking would need a sample selected independently of all three engines and paired results in both directions.

The single reverse result deserves as much scrutiny as the 377. On #29187, which rule lets HoDoKu remove 4 from r2c7 when Rust stops? The [expanded trace](data/hodoku-expanded.tsv) points to template elimination. That one candidate gives us a concrete test for improving Rust. A reputation for excellence, whether inherited or newly earned, cannot tell us which candidate we missed.

### The Myth of the World's Hardest Sudoku

What would a developer learn by testing only Platinum Blonde, AI Escargot, Easter Monster and Golden Nugget? With our engine, the most help any one of them needed was two reveals. In set 5, **721 puzzles exceeded that ceiling**. A benchmark made entirely of famous puzzles would have missed every three-, four- and five-reveal path in this study.

Even within a single engine, “hardest” hides a choice of question. Is it hardest to find a first move, or hardest to finish after someone supplies one? Of the 3,311 puzzles on which Rust could not begin, [2,146 needed just one reveal](data/paths.csv). Conversely, on ten of the thirteen five-reveal puzzles Rust could begin unaided. A test of opening strength and a test of repeated dependence on help would send a researcher to different boards.

The same caution applies to the appeal of a universal technique. Alternating inference chains (AICs) connect many familiar patterns, and the engine selected ordinary AIC 187,985 times. Yet a configuration with ordinary, grouped and complex AIC still stopped on 16,037 puzzles. To claim that a longer chain could break a particular stall, give the starting masks, define the allowed links and exhibit the chain. To claim that no such chain exists takes a different argument. A search that returned empty within its limits cannot supply it.

How many registered techniques does it take to solve every unique Sudoku? **One, if we register an exact solver as a technique.** The less obvious case is worth measuring. In [*One Puzzle, Many Languages*](../../DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md#1-unified-leaderboard), we solved Platinum Blonde with just two top-level operations, the archived Dynamic Nishio search and Naked Singles. The optimized C implementation took a median **25.350 ms** across 21 fresh-process runs. A perfectly accurate headline could stop there. The [257-action trace](../../assets/dynamic-nishio-benchmark/verification/canonical.tsv) supplies the figure that headline leaves out. The solver entered its propagation core **45,312 times**. Counting the names on a menu tells us remarkably little about the work permitted behind each one.

### When Artificial Intelligence Inherits Historical Assumptions

The maintainer recalls AI assistants confidently ranking HoDoKu above Sudoku-Research in reviews that cited no source inspection, named no versions and showed no paired runs. This experience helped motivate the comparison. We did not sample model responses systematically or investigate training data. The episode raises a question about the quality of the review, regardless of how the model arrived at its answer.

The same confidence can flatter a newcomer. In [the maintainer’s account in *Five Extreme Sudoku Puzzles*](../../SUDOKU-SOLVER-RESEARCH.md#9-why-this-matters-for-ai-generated-sudoku-software), a Doubao-generated browser solver reportedly dispatched Platinum Blonde, Golden Nugget and AI Escargot in under 100 ms with little more than a dozen registered techniques. DeepSeek initially praised the design. Only after repeated questioning did its review raise doubts about what the code called AIC, ALS and XY-Chain. It never settled what the final Forcing Nets and Nishio routines actually did.

The program is unavailable. Neither the praise nor the later suspicions can be verified. Our own Platinum Blonde timing gives us good reason to take a fast result seriously. **The reviewer owed the reader a derivation before it offered an endorsement.** A model can hallucinate an explanation of a perfectly correct answer. If it calls a deletion an XY-Chain, it should be able to identify the bivalue cells, follow the alternating links and show why the victim sees both endpoints. A second model confidently repeating the label proves none of that.

#### The example we can audit is our own

Our [archived JavaScript engine](../../SUDOKU-SOLVER-RESEARCH.md#71-observed-complete-replays) had 53 logical keys. It finished all five puzzles in that earlier study, including Golden Nugget and AI Escargot. The then-current Rust engine, with 69 logical keys, stalled on all five. At the [seven exact Rust stopping positions](../../SUDOKU-SOLVER-RESEARCH.md#62-starting-from-the-native-stalls), both tested Studio versions gave up without a move under both Balanced and AllIn. The archived engine found a valid elimination at **every one**. These were separate checkpoint tests, two of which started after an earlier reveal.

Consider Golden Nugget, fixture #22. At the first stop the archive reported a single `dynamicNishioChain` elimination, **r1c1 ≠ 2**. Replaying just the successful assumption took 250 propagation-core calls. [The implementation](../../SUDOKU-SOLVER-RESEARCH.md#72-what-the-source-actually-does) could run pairs, triples, X-Wing and Swordfish inside a hypothetical grid. When those deductions ran out, it could make another candidate assumption inside the first, derive a contradiction, remove the inner candidate and resume the outer search. Nesting was bounded to one additional level.

We called this a [*rogue technique*](../../SUDOKU-SOLVER-RESEARCH.md#8-a-proposed-term-rogue-techniques-数独无赖技巧), our term for an implementation that takes liberties with the inference rules its name promises. A bounded nested contradiction search can produce an excellent proof. The label `dynamicNishioChain` alone tells the reader nothing about that inner search. We stand by the five completed grids. We decline to count them as five demonstrations of standard human techniques.

**Making a solver stop honestly can be a greater technical achievement than making it solve more puzzles.**

Expanding a search procedure until it produces an answer is comparatively straightforward. Establishing precise inference boundaries, enforcing them consistently, preserving verifiable evidence, and refusing to proceed when those boundaries have been exhausted can demand considerably more engineering discipline.

A decrease in reported logical completion rate may therefore represent genuine progress when it results from correcting an improperly defined technique. In such circumstances, the solver has become more trustworthy, even though its apparent solving power has diminished.

AI assistants do much of our migration and research work. That makes uncritical acceptance of generated code particularly dangerous here. An assistant can invent a rule, implement it, write tests that reward its own interpretation and cite the passing tests as evidence that the rule is standard. **A mistaken premise can survive every stage.** We object to assigning a model work beyond its demonstrated competence and then presenting its confidence as expertise. That standard applies just as sharply when the model praises Sudoku-Research. Our claim about HoDoKu merits exactly the skepticism we wanted when an assistant asserted the reverse. Compare the [Rust snapshots](data/rust5.jsonl.gz) with [HoDoKu’s masks](data/hodoku-expanded.tsv). If we misclassified a pair, the cell and digit that contradict us belong in the record.

### More Techniques, More Opportunities for Error?

The archived solver and Studio expose two different failure modes. In the archive, the elimination was sound and we challenged its classification. On Studio’s #258, two proposed eliminations contradicted the unique solution. An answer check can catch the second failure while passing the first. A technique review needs both a solution check and an account of the inference rules.

On **#447** and **#258**, Studio opened with the same two technique labels, in order. It then proposed the same third variant on both boards.

| Studio step | #447 | #258 |
|---|---|---|
| 1 | Franken Senior Exocet | Franken Senior Exocet |
| 2 | Junior Exocet Locked Member | Junior Exocet Locked Member |
| 3 | Junior Exocet Adjacent Target accepted | Junior Exocet Adjacent Target rejected |
| Outcome | Solved in 90 steps | Two proposed deletions contradicted the solution |

Both puzzles had stopped Rust and HoDoKu before their first move. For a developer porting the third rule, #447 alone makes an attractive demonstration. [#258](CASES.md#258) supplies the test that demonstration lacks. A change that simply suppresses the variant could clear the error counter while losing a useful deduction on #447. Test both positions and inspect which conclusions survive.

The 45 rejections cannot establish that larger catalogues cause higher error rates. We lack comparable counts of every opportunity to propose each rule, including searches cut short by time limits. What the experiment does establish is the value of keeping the searcher and its checker separate. Studio’s guard preserved the last valid state and gave us the evidence to challenge a proposal from a solver we use as an upstream reference.

### How Much of Sudoku Remains Unexplored?

There is a tempting analogy with ocean exploration. Sounding the Mariana Trench tells us something extraordinary about one place. It tells us very little about how much of the seafloor we have mapped. Testing a celebrated Sudoku has the same limitation.

Have familiar methods reached a plateau, or are their implementations missing deductions that experienced solvers already know? A useful place to start is [#33](data/shared-zero.csv), where all three engines returned normally without a move. Its opening has 57 empty cells and 216 candidates. Everyone starts with precisely the same information. There is no earlier choice of technique to blame for a missed opportunity.

```text
980760500
004000070
000003009
600009000
030080000
007200050
020000010
005000407
000100205
```

Run `python3 scripts/case.py 33` from the [study directory](README.md) to inspect the opening masks and all three records.

**Can you find one deduction on #33 and show exactly why it holds?** An existing proof that the engines overlooked would expose a gap in their coverage. A proof that needs a different inference rule would give us a reason to study that rule. Either contribution would teach us more than another nomination for the world’s hardest Sudoku.

> **Challenge answered.** [klcc230](https://github.com/klcc230) submitted a proof of r9c2 ≠ 9 and a complete solution. [89 Steps Later](../puzzle-33/RESEARCH.md) checks both and revisits the retired JavaScript solver. The original measurements above are unchanged.

---

**Evidence and attribution.** The repository’s Rust and HoDoKu experiments were joined with the Sudoku Studio measurements supplied by OpenAI Dot in [05d1bf9](https://github.com/Serpens-HBC672/Sudoku-Research/commit/05d1bf9cc0b0ab102b6c27cf4b2ce2804d488169). Studio was not rerun for this synthesis. The [reproduction guide](README.md) distinguishes new checks on public data from the original harness checks, documents the input and tool revisions, and links the machine-readable records.
