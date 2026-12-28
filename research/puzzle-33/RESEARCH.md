# 89 Steps Later — The Return of the “Rogue Technique” on Puzzle #33: A Reassessment and Partial Vindication of Two AI-Generated Approaches

*Dynamic Nishio, Nested Inference, and the Unresolved Boundary Between Deduction and Search*

**The challenge has been met.** [@klcc230](https://github.com/klcc230) submitted a proof that removes 9 from r9c2, then a complete solution. We checked both. When we brought our retired JavaScript solver back for the same puzzle, it finished in 89 steps. It waited until **step 57** to remove the very candidate that opened the submitted proof.

The two approaches disagree on where to begin. They raise the same question for a developer deciding what to put behind a hint button. How much reasoning may a solver perform on a hypothetical board before it owes the player a more precise name for what it did?

[Original submission](submission/README.md) · [Complete proof](submission/puzzle33_complete_solution.md) · [89-step replay](data/legacy.csv) · [Reproduction guide](README.md)

## 1. The challenge we issued

In [16,037 Logical Stalls](../hardest-1905/RESEARCH.md#how-much-of-sudoku-remains-unexplored), the native solver needed at least one explicit reveal on 16,037 of 48,635 hard puzzles. We compared 721 cases requiring three to five reveals with other engines. We picked **Set 5, record 33** for an open challenge because there was no earlier step whose ordering could explain the disagreement we hoped to provoke.

```text
980 760 500
004 000 070
000 003 009

600 009 000
030 080 000
007 200 050

020 000 010
005 000 407
000 100 205
```

There are 24 givens, 57 empty cells, 216 candidates and no bivalue cell. Here is [the original comparison](../hardest-1905/data/comparison.csv) before the first reveal.

| Engine and configuration | Opening steps | Outcome |
|---|---:|---|
| Sudoku-Research, Rust, registry order | 0 | Stalled. Three reveals over the full replay |
| HoDoKu 2.3.0, default | 0 | Give up |
| HoDoKu 2.3.0, expanded | 0 | Give up |
| Sudoku Studio 3.5.0, af01a1a7, Balanced | 0 | AnalyzerGiveUp |

All returned normally. Studio's result comes from the archived run. We make no claim about other configurations. The question was deliberately small.

> Can you find one deduction on #33 and show exactly why it holds?

## 2. An unexpected response from Gemini

Project collaborator **klcc230** answered the challenge using **Google’s Gemini 4 Neon**, according to the contributor attribution supplied to us. The maintainer developed the older web solver with substantial assistance from **Claude**. We use these names to credit the work. We have a submitted certificate on one side and an executable general solver on the other. Neither the model sessions nor how much help each received can be reconstructed from these files.

The first response took r9c2 from {4,6,7,9} to {4,6,7}. The maintainer erased the 9 in the app and tried again. Rust still requested a reveal. Had anything important been achieved?

Yes. A single justified deletion met the challenge. The [second document](submission/puzzle33_complete_solution.md) explains why the next hint was still hard to find. Its author makes **four more eliminations by contradiction** before attempting the argument that finally places a digit.

### Check the opening on paper

Assume **r9c2 = 9**. The only places for 9 in row 6, then row 5, then column 8 are r6c7, r5c3 and r8c8. Now r7c3, r7c7 and r7c9 form a naked triple {3,6,8}. Remove those digits elsewhere in row 7.

Four requirements now have exactly two possible witnesses each.

| Required occurrence | First | Second |
|---|---|---|
| 3 in column 4 | r4c4 | r8c4 |
| 6 in column 4 | r5c4 | r8c4 |
| 3 in row 6 | r6c5 | r6c9 |
| 6 in row 6 | r6c6 | r6c9 |

Exactly four of these eight distinct candidate statements must be true. Regroup them by what prevents two from being true together. The two possible 3s in the central box occupy one group, the two 6s there occupy another, and the alternatives in r8c4 and r6c9 form the last two groups. Each holds at most one truth. Four truths in four groups force **one in each**. This is the counting proof behind the continuous alternating inference chain (AIC) loop.

Both r8c4 and r6c9 are now restricted to {3,6}. Row 6 must put its 8 at c1. That leaves r8c1 with {1,3} and r8c2 with {1,6}.

| Exhaustive choice | Forced in row 8 | Forced via column 4 and the central box | Collision |
|---|---|---|---|
| r8c4 = 3 | c1 = 1, c2 = 6 | r5c4 = 6, so r6c9 = 6 | Rows 2 and 7 both need 6 in column 7 |
| r8c4 = 6 | c2 = 1, c1 = 3 | r4c4 = 3, so r6c9 = 3 | Rows 2 and 7 both need 3 in column 7 |

For example, in the first case row 2 loses its 6 at c2 and c9. Row 7 loses its 6 at c3 through the bottom-left box and at c9 through the column. Both have only c7 left. The second case has the same conflict for 3, with c1 replacing c2 in row 2.

Both choices fail. **r9c2 ≠ 9** follows without assuming uniqueness or knowing the value that eventually occupies the cell.

## 3. Trust nothing, verify everything

A correct final grid alone would have been weak evidence. Any wrong step inside an impossible branch can look harmless if we check only what survives on the main board.

We ran the [submitted JavaScript verifier](submission/verify_puzzle33_complete.js). Its expected grid enters at the end as a comparison. Removing that final comparison still leaves the rule checks and the 27 unit checks intact. We then wrote a [Python checker](scripts/check.py) that reads the submitted step arrays as data, rebuilds candidates from the givens and applies its own rules. It checks both endpoints of each AIC elimination, validates strong and weak links, and commits conclusions only after checking the claimed contradiction on a copy. The two checkers share the proof data. The second implementation independently checks the inference rules, without independently discovering a route.

| Stage | Assume | Failure on that board | Main conclusion | Empty / candidates after follow-ups |
|---:|---|---|---|---:|
| 1 | r9c2 = 9 | Both choices collide in c7 | r9c2 ≠ 9 | 57 / 215 |
| 2 | r6c2 = 1 | c8 loses 3 | r6c2 ≠ 1 | 57 / 214 |
| 3 | r9c6 = 7 | r7c9 empty of candidates | r9c6 ≠ 7 | 57 / 213 |
| 4 | r8c2 = 6 | r2 loses 8 | r8c2 ≠ 6 | 57 / 212 |
| 5 | r1c3 = 2 | r9c5 empty of candidates | r1c3 ≠ 2 | 57 / 211 |
| 6 | r1c3 = 1 | r7 loses 9 | r1c3 = 3 | 56 / 204 |
| 7 | r5c3 = 9 | r5c8 empty of candidates | r6c2 = 9 | 54 / 194 |
| 8 | r4c5 = 7 | c6 loses 5 | r4c7 = 7 | 52 / 182 |
| 9 | r4c2 = 5 | c8 loses 8 | r4c2 = 4 | 50 / 165 |
| 10 | r3c2 = 7 | c4 loses 8 | r3c1 = 7 | 49 / 159 |

Stages 2–10 contain 48, 27, 25, 44, 47, 40, 40, 33 and 20 listed steps inside their respective assumptions. None needs another case split. Three follow-up placements bring the total filled to eight. The remaining 49 cells fall in 58 steps, with no further assumptions. The reconstructed grid preserves all givens and satisfies every row, column and box.

**Audit qualifications.** The overview says five closing AICs. The actual count is six, at steps 13, 14, 15, 22, 26 and 33. We did not validate the proposed SE rating, the discovery history or the assertion that simpler openings have all been excluded. A checkable proof can be found with considerable machine assistance. Its existence cannot establish unaided hand discovery or a minimum reasoning depth.

## 4. The hidden power of four digits

### 4.1 From classical POM to four-digit pattern overlay

The **Pattern Overlay Method (POM)**, also called *templating*, has an established literature and working solver implementations. Its unit of reasoning is the placement of **all nine copies of one digit**. For example, a template for 9 must include every given 9 and place the other copies in candidate cells, exactly once per row, column and box.

Why **46,656** templates per digit on an empty grid? In each of the three horizontal bands, assign its three rows to its three boxes in 3! ways. Independently, in each of the three vertical stacks, assign its three columns to its three boxes in 3! ways. Each box now has one designated row and one designated column. Their intersection fixes its cell. Every template has exactly one such description, giving (3!)⁶ = 46,656.

Filter that family against the current grid. Provided at least one template survives, the **intersection** of surviving templates gives forced positions and the **union** gives all supported positions. Delete the digit from any candidate outside that union. An empty family signals a contradiction.

There is historical precedent for going beyond one digit. [Sudopedia’s POM article, “Multiple Digits”](https://www.sudopedia.org/wiki/Pattern_Overlay_Method#Multiple_Digits), starts from a bivalue cell. One of its two digits must occupy it, and their two templates cannot overlap. This example already combines two ideas that matter on #33. Different digits must stay apart, **and** a cell with no other options must be covered.

| Reference | What the implementation does |
|---|---|
| [HoDoKu’s Templates manual](https://hodoku.sourceforge.net/en/tech_last.php#ts) and [2.3.0 TemplateSolver](https://github.com/PseudoFish/Hodoku/blob/49ccee8e47143bf453fb9ccf4b8fa4dc96efe0bf/src/solver/TemplateSolver.java#L123-L166) | By the January 2020 revision, Template Set and Template Delete already used the intersection and union tests. The [underlying loop](https://github.com/PseudoFish/Hodoku/blob/49ccee8e47143bf453fb9ccf4b8fa4dc96efe0bf/src/solver/SudokuStepFinder.java#L987-L1037) also repeatedly prunes templates conflicting with another digit’s forced positions. That refinement can use information across digits without retaining complete four-template tuples. |
| [Sudoku Studio, PatternOverlayStepSearcher at af01a1a7](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/LastResorts/PatternOverlayStepSearcher.cs#L51-L100) | The searcher precomputes the 46,656 templates and unions the admissible maps separately for each digit. It emits eliminations for unsupported positions. This describes the source, without assuming the Balanced run invoked every available searcher. |

The opening of #33 has **no bivalue cell**. The contributor’s approach generalizes the coverage condition. Choose a digit set *D*, take one template per digit and require the templates to be disjoint. For every empty cell whose entire candidate set lies in *D*, at least one of those templates must occupy the cell. For example, {3,6,8} is already confined to {3,6,8,9}. All four candidates need not be present.

We credit klcc230 for the concrete application and proof on #33. We use **four-digit POM** as a description of this experiment. The sources establish prior use of templates and multi-digit reasoning. They leave open who first described this exact four-digit test or whether the contributor arrived at it independently.

### 4.2 The one tuple that leaves a hole

The submission describes a separate way to *find* the opening. Start with the seven cells whose candidates are confined to {3,6,8,9}.

```text
r7c3   r7c7   r7c9   r8c4   r8c8   r9c3   r9c8
3689   3689   368    3689   3689   3689   3689
```

The counts below follow the four families for 3, 6, 8 and 9 from independent placements to jointly supported ones.

| Filter in our [enumerator](scripts/templates.py) | Remaining tuples | Supporting r9c2 = 9 |
|---|---:|---:|
| Cartesian product of 36, 44, 40 and 11 templates for 3, 6, 8 and 9 | 696,960 | — |
| No two templates share a cell | 69 | 1 |
| Also require r7c3 to be covered | 43 | 0 |
| Require all seven cells to be covered | 43 | 0 |

**Why does one cell suffice here?** Look at the bottom band in the sole disjoint tuple that puts 9 at r9c2. Dots omit all digits outside the four under study. The cross marks a hole.

```text
       c1 c2 c3   c4 c5 c6   c7 c8 c9
 r7     .  .  ×    9  .  6    3  .  8
 r8     .  6  .    3  .  8    .  9  .
 r9     3  9  8    .  .  .    .  6  .
```

Row 7 has already spent all four digits elsewhere. Nothing can fill r7c3. In fact, checking that one cell removes the same 26 tuples as checking all seven, a property of this position.

Every completion induces a surviving tuple. A surviving tuple might still fail to extend to a completion. That one-way implication suffices to delete any candidate for these digits absent from **every** surviving tuple.

| Digit | Unsupported locations |
|---|---|
| 3 | r4c5, r7c1, r7c5, r9c5 |
| 6 | r5c6, r5c7, r7c6 |
| 8 | r4c8 |
| 9 | r9c2 |

### 4.3 Did the choice of digits matter?

We reran the [same test](scripts/templates.py) for **every nonempty subset of up to four digits**. Each run started with the original 216 candidates. We counted a group as productive if at least one candidate for a selected digit had no support in any surviving tuple. We never transferred deletions between groups.

| Digits selected | Groups tested | Groups yielding deletions |
|---:|---:|---:|
| 1 | 9 | 0 |
| 2 | 36 | 0 |
| 3 | 84 | 0 |
| 4 | 126 | **1** |

Only **{3,6,8,9}** yielded deletions, exactly the nine above. Four is therefore the minimum group size for this particular support test on the opening grid. The result says nothing about the minimum size of a proof using other rules, or about algorithms that repeatedly combine information from different groups.

### 4.4 Can Rust continue?

We tried giving Rust a head start. The [native probe](scripts/probe.rs) held the givens, technique order and no-reveal policy fixed.

| Prior deletions | Candidates | Further Rust steps | Empty cells |
|---|---:|---:|---:|
| None | 216 | 0 | 57 |
| Only r9c2 ≠ 9 | 215 | 0 | 57 |
| All nine above | 207 | 0 | 57 |

The nine deletions win the opening challenge and still leave Rust stuck. This experiment injects one batch. A solver rerunning template analysis on every new state could behave differently.

## 5. Calling Claude’s solver back from retirement

Our [earlier investigation of five extreme puzzles](../../SUDOKU-SOLVER-RESEARCH.md) questioned what the old web solver hid behind a technique name. Our [fixed-trace benchmark](../../DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md) then measured how expensive that behavior could be on Platinum Blonde. The new submission gave us a reason to retrieve the same [archived JavaScript](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html) and ask two different questions.

**Can it verify klcc230’s opening?** Given the original candidates and the assumption r9c2 = 9, static propagation stopped without a contradiction. Dynamic propagation reached one in seven calls to the propagation core. Neither targeted probe received a solution grid. This establishes agreement on the candidate. The legacy dynamic list does not even include an AIC finder, so we cannot credit it with the same proof.

**What does it do when left to choose?** With the archived technique order, Dynamic Nishio removes 1 from r1c3 at step 1 and 2 from that same cell at step 4. A naked single places **r1c3 = 3** at step 5. This is also the first placement in the submitted proof, there reached at breakthrough 6. The JS solver eventually places 9 at r6c2 at step 57, removing 9 from r9c2 by ordinary peer exclusion.

The [complete replay](data/legacy.csv) ends at the same valid grid in **89 recorded steps**. We measured 67.39 seconds on the initial local run. This is a single observation, unsuitable for ranking engines.

| Recorded technique | Steps |
|---|---:|
| Naked single | 52 |
| Nishio chain | 15 |
| Locked candidates | 7 |
| Dynamic Nishio chain | 4 |
| Hidden single | 4 |
| ALS-XZ, naked pair, hidden unique rectangle, AIC, unary chain, hidden pair, finned swordfish | 1 each |

The archived harness checks each action against the reference solution and can veto an Exocet proposal. No Exocet appears in the accepted trace. No soundness error or brute-force step was recorded. This is a **guarded replay**. Unlike the submitted proof, it includes a uniqueness technique. Agreement with a solution cannot certify every internal inference or establish the absence of rejected proposals.

## 6. 1,904 propagations for four eliminations

We restored each pre-step grid **and candidate mask**, called the dynamic finder afresh, and checked that it returned the same elimination. We then reran just the winning assumption. These are calls to the propagation core. Each call can perform many deductions.

| JS step | Elimination | Search calls | Winning assumption alone | Other calls |
|---:|---|---:|---:|---:|
| 1 | r1c3 ≠ 1 | 34 | 34 | 0 |
| 4 | r1c3 ≠ 2 | 17 | 17 | 0 |
| 6 | r1c6 ≠ 2 | 1,310 | 792 | 518 |
| 9 | r1c6 ≠ 4 | 543 | 55 | 488 |
| **Total** | **4 candidates** | **1,904** | **898** | **1,006** |

![Search calls split by cost of the winning assumption and all other calls](figures/calls.svg)

At step 9, knowing which assumption to try cuts the work from 543 calls to 55. At step 6, even with that advantage, the engine spends 792 calls. Neither number tells us the length of the shortest proof. The 1,904 calls cover these four successful finder invocations only. They exclude other techniques, unsuccessful invocations elsewhere, and our diagnostic reruns.

The [source](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4374-L4497) explains how that much work fits behind one hint.

1. Static propagation uses naked singles, hidden singles and locked candidates.
2. Dynamic propagation adds naked and hidden pairs and triples, X-Wing and Swordfish.
3. When those stall, the engine tries candidates inside the hypothetical board. An inner contradiction under static propagation removes a candidate **only on that board**. The outer process may resume and repeat. The inner call cannot start another dynamic search.
4. One dynamic finder invocation has a shared outer/inner budget of 6,790 calls. Detailed display recomputation has a separate 800-call budget and a 30-step display threshold.

The archived engine thus has a limit on depth, another on work, and another on what a player can inspect. Calling all three “difficulty” loses information.

## 7. Were we wrong about Dynamic Nishio?

Our [original definition of “rogue technique”](../../SUDOKU-SOLVER-RESEARCH.md#8-a-proposed-term-rogue-techniques-数独无赖技巧) concerned an implementation acquiring powers **outside the definition it claims to implement**. The expression is local to this project. It says nothing about a model's character, and we would not use it to classify someone else's work without first identifying the rule that was exceeded.

Here is a useful test of our own consistency. Suppose we published the four-slot argument and its two branches under the label “Naked Triple.” The triple really occurs. The deletion is correct. The label would still be indefensible. Now publish the same argument with both assumptions, the loop and the two terminal contradictions visible. What objection remains? A reader might reasonably decline to perform it by hand, but we would accept the deduction.

That is the extent of the **partial vindication**. The Gemini-assisted submission earns credit for a replayable opening and a complete certificate. The Claude-assisted solver earns credit for independently finding a successful route with bounded nested inference. The submission says little about what it cost to find its proof. The solver says a great deal about search cost and too little in its ordinary step label about the proof. Neither result settles the historical meaning of Nishio.

This project relies heavily on AI for migration and research. That gives us a particular obligation to apply the same test when a model flatters our work and when it challenges us. A confident claim that three mature engines exhausted the available logic would have failed on the first candidate. A confident claim that an AI invented a technique would require evidence of priority that we do not have.

## 8. When does deduction become search?

Consider a candidate *x* at state *S*. Fix a set of sound inference rules *R*. If we can exhibit a sequence of those rules from *S* with *x* assumed true to an empty cell domain, a missing house digit or a direct conflict, then *x* can be removed. Failure to find such a sequence leaves the candidate unresolved. A timeout has exactly the same evidentiary value as a missed idea.

Search enters when we choose *which* candidate, implication, template or branch to explore. The proof has a different burden. It must show why the chosen steps follow and why every required alternative has been accounted for. A two-way split is valid because the cell has exactly two candidates **at that point**. Restricting a four-way split to the two branches that happen to fail would be a serious error.

[HoDoKu’s discussion of forcing nets](https://hodoku.sourceforge.net/en/tech_last.php#fn) and [Denis Berthier’s work on chains, braids and T&E](https://arxiv.org/abs/1304.3210) give useful context for separating dependencies from nesting. Our depth counts describe simultaneous assumptions in this particular certificate. Translating them into a T&E classification would require matching the underlying rule sets and establishing the relevant bounds. We have not done so.

For #33, the opening uses a second assumption inside the first. The following nine contradictions need only one assumption at a time, yet some use long sequences of AICs and subsets. A template enumerator can justify the opening without either branch while exploring many partial placements. Which one is simpler depends on whether we count nesting, explored states, or work a reader must do.

## 9. The developer’s dilemma

The maintainer had already debated dynamic forcing chains (DFC) before retiring the legacy version. Asking for it back now feels uncomfortable. If we restore the implementation because it solved a favorite puzzle, what was the point of drawing a boundary? If we refuse to reconsider it after a contributor supplied a checkable argument, what was the point of issuing a challenge?

The practical question comes from the person who erased the 9. **What should the next tap on Hint promise?** A player might accept an alternating chain on the current board and decline a 48-step proof on a hypothetical one. A researcher may want the entire tree, including the cost of finding it. A single score and a short technique name cannot communicate both promises.

The maintainer suggested a narrower experiment. Remove the independent fish and subset finders from the hypothetical board. Permit singles and rebuild AIC links after each justified change. That makes the permitted operations easier to list, but an AIC can recover effects also expressible as other techniques. And a plain open chain would omit the continuous loop used in the submitted opening. We have no result showing that this restriction alone solves #33.

## 10. Rehabilitation, regulation, or replacement?

We leave the native registry unchanged. The following alternatives deserve separate experiments on identical candidate snapshots.

| Option | What to test | What would change our minds |
|---|---|---|
| Restore legacy DFC | Preserve its inner static pass, ordering and budgets as an experimental control | Can a second checker replay all committed conclusions, including the inner contradictions? |
| Specify a restricted DFC | Publish the permitted rules at each depth, record each parent assumption and prohibit recursive dynamic calls | How many gains survive when every branch needs a certificate? |
| Dynamic AIC | One outer assumption, singles, ordinary candidate links, no inner guesses. Test continuous loops and grouped nodes separately | Can we explain an opening without importing another full solver? |
| Joint templates | Fix the digits, enforce disjointness and coverage, certify unsupported candidates. Discard incomplete enumerations | Do further batches move the 207-candidate stall? |
| Retain current limits | Preserve the existing Rust baseline and the right to stop | Are the gains elsewhere worth the latency and explanation cost? |

Start with #33, then replay the [archived stalls](../hardest-1905/README.md) and a held-out sample. Measure first deductions, complete no-reveal solves, invalid actions, unverified proofs, maximum simultaneous assumptions, proof length, search work, timeouts and median/P95 latency. Count a budget exit separately. Test transposes and digit relabelings. Give the checker no final answer. Use a separate solution comparison to catch regressions.

A reasonable first engineering decision is to accept the certificate into the research archive today and defer any new hint policy. A proof reader and a proof finder have different jobs. We can build the former before committing to the latter.

## 11. An open question to the Sudoku community

**What should a logical Sudoku solver be allowed to do inside a hypothetical assumption?**

A particularly useful response would give a shorter opening on the original 216 candidates, a next move on the 207-candidate state, or an existing published rule that captures either argument. Please include the permitted primitives, every split and enough intermediate state for an independent replay. We welcome a correction to our terminology as much as a new elimination.

We once retired Dynamic Nishio because we believed that a solver should know when to stop. Today, we are left with a more difficult question.

**What if we taught it to stop too early?**
