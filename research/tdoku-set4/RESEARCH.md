# 259 Runner-Hours Later — How Much Sudoku Logic Does a Second Buy?

*Solving power, computational cost and the limits of answer checks across 2,086,546 puzzles*

**Sudoku-Research · 29 December 2026** · [Methods and data](README.md) · [Correctness audit](CORRECTNESS.md) · [Legacy replay and open challenge](CHALLENGES.md)

Give each engine **one second per puzzle** on our 14,944 paired records. Sudoku-Research completes 1,266 puzzles without a reveal. Sudoku Studio AllIn completes none. Give each **one minute** and Studio leads 1,637 to 1,266. At the end of the experiment Studio has 7,038 completions. Both tested HoDoKu releases have zero.

Those are deadlines applied retrospectively to the recorded times. The workload deliberately overrepresents puzzles on which Rust struggled. The experiment answers two different questions a solver developer faces. How much can we finish while a player waits? What can we still discover if the researcher is prepared to wait much longer?

We began with a full replay of the repository's deduplicated Tdoku Set 4. Rust completed **1,304,517 of 2,086,546** puzzles by deduction. We then tested three external builds on a frozen sample, audited 832 proposals that Studio rejected, and returned to the retired web application for the three most costly Rust failures by reveal count. That last experiment changed our assessment of a technique we had once called “rogue”.

## 1. The cost of finding out

| Workload | Scored records | Elapsed across attempts | Runner-hours |
|---|---:|---:|---:|
| Rust Native, full Set 4 | 2,086,546 | 8 h 16 m 44 s | 143.08 |
| HoDoKu 2.3.0 | 14,944 | 6 m 51 s | 1.23 |
| HoDoKu 2.6.0 | 14,944 | 4 m 55 s | 1.25 |
| Studio 3.4.2 AllIn | 14,944 | 6 h 18 m 43 s | 113.26 |
| Studio packaging failure before the successful run | 0 | 2 m 49 s | 0.53 |
| **Total** | **2,131,378 engine–puzzle records** | | **259.34** |

The total comes from 648 [job intervals](data/jobs.csv) summed to the second. Parallel jobs overlap in real time. The sum measures occupied runner time, distinct from CPU consumption, billing and the time a researcher spent waiting. Local preparation, analysis and the separate three-case web replay are excluded.

One Rust shard failed. The first attempt lasted 7 h 34 m 30 s. Retrying shard 59 and collecting the results took 42 m 14 s. Including the wait between attempts, the run spanned **9 h 58 m 06 s**. Counting only the final successful attempt would make a two-million-puzzle experiment appear to have taken 42 minutes.

The two HoDoKu runs illustrate a second trap. Version 2.6.0 finished the batch earlier, yet the sum of its runner intervals was slightly higher. Parallel batch duration alone tells us little about the latency of a single deduction or solve.

## 2. Where Rust ran out of moves

At exhaustion the [research driver](../../native/core/examples/research.rs) records the position, explicitly reveals one digit and resumes ordinary search. We stop giving credit for an unaided solution at the **first** reveal. The rest of the run measures how often the same policy gets stuck again.

| Reveals | Puzzles | Zero deductions before first reveal | Median full replay |
|---:|---:|---:|---:|
| 0 | 1,304,517 | — | 191 ms |
| 1 | 593,953 | 183,911 | 256 ms |
| 2 | 158,619 | 39,517 | 277 ms |
| 3 | 25,723 | 5,071 | 307 ms |
| 4 | 3,287 | 555 | 330 ms |
| 5 | 408 | 64 | 372 ms |
| 6 | 36 | 6 | 371 ms |
| 7 | 3 | 0 | 457 ms |

**62.52%** finished unaided. Of 782,029 stalls, 229,124 occurred before even one elimination. None of the three seven-reveal cases belonged to that opening-stall group. A puzzle can yield an opening move and still require repeated help. Reveal counts depend on the order of the techniques and which digit the fallback supplies.

The census recorded **188,936,893 steps**, including 1,003,785 reveals. Only 115,488,847 steps belong to the unaided prefixes, including all steps of completed logical solutions. Using the full trace to explain which techniques got us past the opening would credit deductions made possible by revealed digits.

Among the 552,905 runs that made progress and then stalled, the last successful step was `dynamicChain` in 341,180 cases (61.7%). This identifies a useful place to inspect the next candidate state. It does not show that the chain caused the stall. Across the census, [technique counts](data/techniques.csv) distinguish all moves, unaided moves, complete unaided runs and the final move before intervention.

### Difficulty depends on the question

The peak SE-style rating reached 10.60 in at least half of the unaided completions. The peak alone barely distinguishes the upper tail. The median cumulative SE-style score was 261.30, with a maximum of 829.30. **#1350821** attained that maximum and both maximum cumulative project weights for YZF (35,024) and HoDoKu (35,098). The slowest unaided replay was a different puzzle, **#85057**, at 1.713 seconds. The [score distributions](data/census.csv) use the project's own registry. Once a reveal occurs, the 12.00 sentinel and its cumulative weight also enter the run.

In the [earlier study](../hardest-1905/RESEARCH.md), Rust completed 67.03% of the SE 11+ Set 5 and 72.00% of the 375 backtracking-oriented Set 6 controls. The retained Set 4 fraction is lower than both. The [asset split](../../assets/tdoku/README.md) assigned all exact overlaps to the smaller collections first. The labels describe historical selection criteria. They do not order the difficulty of these three disjoint collections for this engine.

## 3. Two measures of performance

If speed means puzzles per second, dividing coverage by speed rewards a slower engine at fixed coverage. We use **coverage divided by mean time per attempt**, equivalently coverage multiplied by throughput.

For N inputs, S completions without a reveal and recorded seconds tᵢ, the yield per hour is

**3,600 × (S / N) ÷ (Σtᵢ / N) = 3,600 × S / Σtᵢ.**

A quick failure earns zero credit. Every failure still consumes time. A selective engine could improve this number by abandoning expensive cases, so we always publish coverage and completion deadlines alongside it. The unit is a recorded puzzle-timer hour, separate from the runner-hours in the title.

| Engine on the same 14,944 inputs | Completions | Median | P95 | Sum of puzzle timers | Completions per timer-hour |
|---|---:|---:|---:|---:|---:|
| Rust Native | 1,266 | 0.270 s | 0.540 s | 1.197 h | **1,057.5** |
| HoDoKu 2.3.0 | 0 | 0.657 s | 2.424 s | 3.915 h | 0 |
| HoDoKu 2.6.0 | 0 | 0.664 s | 2.479 s | 3.907 h | 0 |
| Studio 3.4.2 AllIn | **7,038** | 54.188 s | 289.467 s | 368.484 h | **19.1** |

The measured yield ratio is about **55 to 1** in Rust's favor on this workload. For comparison, the Rust census yields 9,211 unaided completions per timer-hour on a much less concentrated mix of failures. That ninefold change in apparent productivity with the same engine is a warning against comparing scores from different workloads. Rust pays for the entire replay even when a first reveal has already disqualified it. A Rust time-to-first-stall series was never recorded. HoDoKu reuses JVMs. Studio starts a separate process per puzzle, exports snapshots and runs a far broader search. Different runners, concurrency, process boundaries and instrumentation limit how far this ratio travels. It cannot isolate programming language performance or predict phone latency.

![Completed puzzles as the per-puzzle deadline increases](figures/deadlines.svg)

For each deadline we count completed logical solutions whose observed timer fits the budget, keeping the denominator fixed. At 30 seconds Studio has 191. Its 1,267th completion arrives at **54.186 seconds**, overtaking Rust. At two minutes it has 4,518. These thresholds describe one run of a fixed configuration. A solver designed to change strategy under a deadline could trace a different curve.

### Removing differences in completion status

On the **1,114 puzzles both Rust and Studio solved unaided**, Rust finished earlier on all 1,114. Their median times were 184.86 ms and 118.40 s. The median of the **individual Studio/Rust ratios** was 608.6. With Studio's internal timer it was 608.1, so process startup alone cannot explain the difference. Even the 340 shared successes outside the five-label audit screen had a median wall-time ratio of 598.5.

This subset is useful for comparing the cost of reaching a common goal. It is biased toward puzzles both engines can handle. The larger comparison also records the thousands of occasions on which spending more time bought Studio a solution Rust never found.

## 4. Which puzzles does the extra search buy?

We sampled 10,000 records by Rust reveal count, including **all 3,734 with four or more reveals**. We separately selected 5,000 Rust opening stalls. The two lists overlap on 56 records. The paired set of 14,944 unique IDs is a deliberate stress test. Rust's 1,266 successes were fixed by the sampling plan.

| Rust reveals | Primary sample | Studio solved | Normal stop | WrongStep | Timeout or other |
|---:|---:|---:|---:|---:|---:|
| 0 | 1,266 | 1,114 | 74 | 8 | 70 |
| 1 | 1,500 | 457 | 955 | 60 | 28 |
| 2 | 1,500 | 636 | 748 | 95 | 21 |
| 3 | 2,000 | 1,118 | 724 | 122 | 36 |
| 4 | 3,287 | 2,064 | 936 | 208 | 79 |
| 5 | 408 | 284 | 87 | 18 | 19 |
| 6 | 36 | 25 | 7 | 2 | 2 |
| 7 | 3 | 3 | 0 | 0 | 0 |

Weighting **only the primary strata** by their sizes in the census gives an estimated Studio completion rate of **67.71%** on Set 4, with an approximate 95% sampling margin of **±1.31 percentage points** under the [hash sampling assumptions](README.md#sampling-and-inference). This compares with Rust's measured 62.52%. Studio did not run the full corpus. The interval excludes systematic effects from search settings, defects and timing variation. It measures recorded completions under the tested policy, without certifying every proof.

The striking reversal is within the assisted strata. Studio solved 30.5% of the sampled one-reveal puzzles and **312 of all 447** puzzles needing at least five reveals (69.8%). Rust's hardest tail is an unusually good place to find alternative strategies.

Across all paired records Studio solved 5,924 that Rust could not finish unaided. Conversely, Rust solved 74 on which Studio stopped normally. The remaining non-successes among Rust's completions included timeouts and rejected steps. Treating those as proven failures of logical reach would overstate Rust's advantage.

### Even two stalls can differ

There were **6,729** records with ordinary exhaustion in all three engines. Comparing Rust's first stall with Studio's terminal state on those records gives a more discriminating test than counting steps.

| Endpoint relationship | Records |
|---|---:|
| Identical placements and all 81 masks equal | 5,286 |
| Same placements, Rust retained a strict subset of candidates | 817 |
| Same placements, Studio retained a strict subset | 460 |
| Same placements, each removed something the other retained | 103 |
| Different placements | 63 |

Of these, **3,987** yielded no opening step to any engine. They form the [public challenge](CHALLENGES.md#a-public-challenge-with-a-small-first-target). We exclude every timeout and error. Compared with the earlier 56-case challenge, both the sample design and the Studio build and settings changed. The counts cannot measure a trend in the difficulty of Sudoku.

## 5. A familiar name is a poor substitute for a version check

Both HoDoKu builds returned Give Up on all 14,944 puzzles, including the 1,266 Rust successes. Their **19,948 step labels and resulting candidate snapshots matched in order, puzzle by puzzle**. Each version issued 1,471 internal warnings across 424 puzzles. We detected no accepted action conflicting with the unique answer.

We compared [PseudoFish 2.3.0](https://github.com/PseudoFish/Hodoku/tree/2.3.0/src/solver) with [wyzelli 2.6.0](https://github.com/wyzelli/HoDoKu/tree/2.6.0/src/solver). Both tags point to the same Git tree for the 22 Java files under `src/solver`, `606b1ec7721ec2005d43dde3d6acf8059524f763`. That directory was unchanged across the two release tags. The observation says nothing about later development commits, interface work or code outside the directory.

This project uses AI extensively to port techniques and audit experiments. That makes an especially common shortcut worth challenging. A model can repeat a historical engine's reputation, treat a newer release number as evidence of stronger deductions, and skip checking both sources and puzzles. Here the source tree and the measured trajectories settle a narrower question with much better evidence.

HoDoKu still found moves worth studying. Among the 5,000 Rust opening stalls it advanced on 17. Eight opened with Kraken Fish Type 2, five with Template Delete and four with forcing nets. A zero in the completion column hides those leads. The five template deletions are concrete starting points for revisiting [pattern overlay](../puzzle-33/RESEARCH.md).

## 6. The promise and the risk of Exocet

Among those same 5,000 opening stalls, Studio solved 1,362. **1,357 began with an Exocet label.** Junior Exocet Locked Member accounted for 601 openings, Franken Senior Exocet for 559 and Mutant Senior Exocet for 162. That concentration gives us a better research agenda than a list ranked by frequency across easy cleanup moves. An opening label locates a promising structure. Only controlled removal can establish how much it contributes.

The release also exposed a serious defect. Studio recorded **832 WrongStep outcomes** with **1,599 proposed eliminations** that would have erased required digits. It intercepted them. We independently rechecked the conflicts. The other outcomes were 7,038 successes, 6,803 ordinary stops, 59 cancellations, 205 hard timeouts, six NotImplemented results and one exception.

The [correctness audit](CORRECTNESS.md) traces the five implicated labels through successful paths. Of the 5,924 Studio solutions beyond Rust, **477** used one or more of them and **5,447** did not. It would be unfair to dismiss those 5,447 successes. It would be equally careless to turn every accepted conclusion into a certificate of sound reasoning.

For a production solver, we would start with the strongest opening variants, reproduce the precise premises and keep implementations with known counterexamples out of the release until repaired. A guard that catches a defect is valuable. It cannot repair the inference that produced it.

## 7. Three wins for a retired solver

All three seven-reveal cases fell to Studio. They also fell to the archived **JavaScript application running its embedded WASM engine**. With the Exocet answer filter removed, it followed the same 312 actions, including 18 Dynamic Nishio hits. Switching to the explicit per-technique dispatcher preserved all 312. Removing only the Dynamic Nishio entry then stopped all three runs after 3, 5 and 3 moves.

This gives the technique a firmer place in our history. In [the #33 study](../puzzle-33/RESEARCH.md), a technique we had criticized found a reproducible route through a difficult opening. Here we could remove it, leave the other dynamic chains available, and watch three completed paths disappear. The [case study](CHALLENGES.md) explains precisely what changed and what a human-readable proof would still have to show.

## 8. What we would build next

For an interactive solver, keep the fast search path and measure latency to the **first justified hint** separately. This experiment measured whole runs. For offline analysis, investigate the Exocet openings that unlocked Rust's zero-step sample. For nested search, require an explicit budget and a replayable account of what happened inside each assumption.

The remaining question is open to anyone. On [#1978586](CHALLENGES.md#a-public-challenge-with-a-small-first-target), all three engines stopped before their first deduction. Rust eventually needed six reveals. Can you justify **one** move from the original givens?

That would establish a specific gap in these implementations. A million failed searches cannot establish a limit on human reasoning. One sound deduction can show exactly where to look next.
