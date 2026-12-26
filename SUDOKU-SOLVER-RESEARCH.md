# Research Report: Five Extreme Sudoku Puzzles, Sudoku Studio, and the Limits of Forcing-Chain Claims

**Sudoku-Research · Comparative solver study and maintainer's position · 22 December 2026**

> **Historical study:** “current” in this report denotes the explicitly pinned 69-technique native snapshot below, not the rolling main branch. See the [current 76-technique logical regression](逻辑基准.md) and [subsequent sixth-puzzle study](assets/sixth-stall/RESEARCH.md). The measured data and conclusions below are preserved; the newer engines were not retroactively substituted.

This report is a technical investigation, not a product advertisement or a contest in which the solver that reaches the most final grids automatically wins. It documents five difficult puzzles that the current native Rust engine cannot complete under its registered logical techniques alone, compares them against the upstream Sudoku Studio engine maintained by [kyoyama-kazusa](https://github.com/kyoyama-kazusa/Sudoku), and examines why our archived JavaScript solver appears to outperform both on these particular inputs. The apparent advantage exposes a problem with our own earlier definition of logical solving.

The experimental findings, interpretation of technique semantics, and the maintainer's personal recollection are distinguished throughout. No claim is made that an incomplete replay proves a puzzle mathematically unsolvable without guessing, or that five selected puzzles establish a universal solver ranking.

## 1. Principal findings

- The current native implementation registers 69 logical technique keys and one separately invoked answer-reveal operation. The repository's [57-puzzle logical regression](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/%E9%80%BB%E8%BE%91%E5%9F%BA%E5%87%86.md) records 52/57 completed puzzles and 4,441 verified moves. The five remaining cases are the focus of this study.
- Replaying those five cases with the native Rust core produced five initial logical stalls. With an explicit single-cell reveal and a return to the logical registry, all five can be completed; #22 and #39 require two reveals apiece in the tested route, for seven reveals in total.
- Sudoku Studio v3.4.2 and a separately compiled snapshot of upstream main both failed to produce a single additional deduction at **all seven exact native stall positions**, with the Balanced and AllIn profiles and brute-force search disabled. These are matching candidate states, not merely matching collections of placed digits.
- The archived JS solver completed all five originals in 531 steps and returned a valid `dynamicNishioChain` elimination at all seven native stalls. Its successful paths used 69 ordinary Nishio steps and 15 dynamic Nishio steps. The label does not establish that those deductions satisfy our present technique-definition standard.
- The legacy dynamic propagator is substantially more permissive than the current Rust and upstream C# chain implementations. It invokes independent puzzle techniques and, when they stall, performs an additional layer of candidate-assumption search inside the hypothetical grid. That design explains its exceptional local solving power without demonstrating superiority as an accurately classified human-technique engine.

**The project's position is that honest incompleteness is preferable to an inflated logical completion rate.** An explicitly labeled exact-solver reveal is not a defect in research integrity; disguising general-purpose search under a prestigious technique name is.

## 2. Tested versions and scope

| Implementation | Exact reference | Runtime / test scope |
| --- | --- | --- |
| Sudoku-Research native core | [main @ `74ed920`](https://github.com/Serpens-HBC672/Sudoku-Research/commit/74ed920dd76220ce729a43c709dd76c84e9bfeba), `sudoku-core` 0.1.0; app default version `4.0.0-dev` | Rust 1.88.0, Linux x86-64; host execution of the same Rust core used by the Android app, not an Android UI or JNI performance test. |
| Sudoku Studio release | [v3.4.2](https://github.com/kyoyama-kazusa/Sudoku/releases/tag/v3.4.2) | Official release algorithm assemblies, including Sudoku.Core; .NET 9.0.321 host SDK. |
| Sudoku Studio upstream source | [main @ `af01a1a`](https://github.com/kyoyama-kazusa/Sudoku/commit/af01a1a7c35649b0e4a439d3be735c113ea20fd4) | Source-built SystemExtensions, Sudoku.Core, Sudoku.Analytics.SourceGeneration and Sudoku.Analytics; .NET SDK 11.0.101, Linux. |
| Sudoku-Research legacy web solver | [`legacy/web-final` @ `1338524`](https://github.com/Serpens-HBC672/Sudoku-Research/commit/1338524a448dc6d6a3b6d662061b262bb806572e) | Original HTML JavaScript algorithm code, via its archived Node VM oracle harness. No browser UI was involved in the replay. |

The exact release archive was `SudokuStudio_v3.4.2.zip`, with SHA-256 `41221a622a3f294ad5e2e82a1da5b396ad163c04808e0f83d0840781c0a3e2ca`, checked against the published digest. The Windows executable was not run as a GUI on our Linux host; the experiment directly invoked its released algorithm libraries. For main, the upstream algorithm libraries were built from source without changing their algorithm implementation; platform-specific build settings were adapted for Linux. This avoids presenting results from an independently rewritten C# solver as results from Sudoku Studio.

The upstream repository is a major technical reference for Sudoku-Research, particularly for sophisticated pattern definitions and their implementation details. It deserves to be treated as a serious research comparator, not as a convenient opponent selected for a promotional benchmark.

## 3. The five benchmark puzzles

The following IDs refer to the pinned [public benchmark corpus](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt), not a ranking of difficulty. Chinese origin labels are reproduced verbatim from the fixture, including its historical attributions; these are corpus annotations, not independently authenticated authorship claims. Difficulty scores are the legacy solver's own SE-style estimates, **not externally measured Sudoku Explainer ratings**.

| ID | Corpus metadata (original) | Givens | Legacy peak | Legacy cumulative |
| --- | --- | ---: | ---: | ---: |
| [#21](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt#L529) | Jean-Paul Fiore(JPF)『Easter Monster/复活节怪兽』 | 21 | 10.6 | 389.0 |
| [#22](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt#L555) | Tarek(Thomas Snyder)『Golden Nugget/金块』 | 21 | 10.6 | 659.9 |
| [#24](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt#L607) | Arto Inkala『AI Escargot/AI蜗牛(2006)』 | 23 | 10.6 | 363.4 |
| [#39](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt#L997) | 百度贴吧『数独吧-钓鱼题』 | 23 | 10.6 | 397.4 |
| [#40](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/fixtures/benchmark.txt#L1023) | 百度贴吧『数独吧-@大冢爱-数独软件优劣测试盘面』 | 23 | 10.6 | 394.1 |

Input grids, row-major, with `0` representing an empty cell:

```text
#21  100000002090400050006000700050903000000070000000850040700000600030009080002000001
#22  000000039000010005003005800008009006070020000100400000009008050020000600400700000
#24  100007090030020008009600500005300900010080002600004000300000010040000007007000300
#39  003006080000100206000070004009008060030040001070200000300005000005000600980000050
#40  005300000800000020070010500400005300010070006003200080060500009004000030000009700
```

Reference solutions:

```text
#21  174385962293467158586192734451923876928674315367851249719548623635219487842736591
#22  751864239892317465643295871238179546974526318165483927319648752527931684486752193
#24  162857493534129678789643521475312986913586742628794135356478219241935867897261354
#39  123456789457189236896372514249518367538647921671293845364925178715834692982761453
#40  145327698839654127672918543496185372218473956753296481367542819984761235521839764
```

The corpus records unique solutions. The native replay checks uniqueness and the exact-solver control returned the reference solutions for all five. In the study, all returned assignments and eliminations were checked against those reference solutions. This is necessary evidence of action soundness for these cases, but is not, by itself, a proof of a technique's general correctness.

Easter Monster, Golden Nugget and AI Escargot are recorded as named historical challenge grids. The other two are community challenge/test grids from Baidu Tieba. Their particular value is that they expose a genuine boundary between a large set of well-defined techniques and a more general contradiction-search strategy. They provide challenging regression cases for future Exocet, advanced chaining, fish and locked-set research; they are not merely large numbers generated by a difficulty calculator. Platinum Blonde (#23) is relevant to the development history of the old propagator, but it is **not** one of the five unresolved cases in this study.

## 4. Experimental protocol

1. Replay the Rust logical registry in registration order, choosing the first applicable deduction and applying it. Exclude `bruteForce`. Stop at the first state for which the full registered logical chain produces no result. Independently validate each action and the original givens. The pinned [logical replay example](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/native/core/examples/logic_benchmark.rs) exports the resulting grid, masks, step count and ordered trace.
2. Replay a rating-ordered native route (ascending SE-style weight, then base rating); if no logical action is available, record the complete state immediately before explicitly invoking a single-cell exact-answer reveal. Resume the logical chain after the reveal. Confirm the initial stalls from the two orderings match cell-for-cell and mask-for-mask. Retain secondary stall states after a prior reveal separately.
3. Feed each original puzzle and each of the seven captured states to released and source-built Sudoku Studio using both Balanced and AllIn analyzers. Exclude the brute-force searcher and any last-resort template/overlay/Bowman-style searchers if present in the selected analyzer. In these analyzer lists, brute force was the excluded searcher actually present. Test current main's Pattern Overlay separately.
4. Crucially, reconstruct each checkpoint using the original givens, insert the intervening placed digits as modifiable values, and set all empty-cell candidate masks via the C# grid interface. Assert that all 81 digit values and candidate masks agree with the Rust input. Do not regenerate candidates from the current digit string alone: doing so would undo previous logical eliminations and invalidate the comparison.
5. Invoke the archived JS oracle on the original puzzles, using its own registered ordering, and separately on the exact seven checkpoints. Check all outputs against the supplied answers. For each returned dynamic contradiction, run the corresponding candidate assumption directly through the archived dynamic propagation function and confirm a contradiction without a budget abort.

No engine was patched with an answer to manufacture a hit. The two JSON experiment records contain the original inputs, traces, checkpoints and analyzer outputs; the numerical tables and exact snapshots below transcribe those records. The JS oracle does retain its historical reference-solution guard for Junior/Senior Exocet selection; this is explicitly disclosed rather than treating the archive as an entirely answer-blind engine. The dynamic Nishio finders themselves use the grid and candidate masks, not the reference answer. Reference answers in the native and C# comparison were used for validation outside technique selection. This study is about deduction scope, not an apples-to-apples latency benchmark.

## 5. Native Rust: the actual stopping boundary

| Puzzle | Verified logical steps before first stall | Empty cells | Last native technique | Explicit reveals in the rating-ordered route |
| ---: | ---: | ---: | --- | --- |
| #21 | 4 | 59 | `nakedTriple` | 1: r1c2 = 7 |
| #22 | 2 | 60 | `juniorExocet` | 2: r1c4 = 8; r1c5 = 6 |
| #24 | 5 | 57 | `dynamicChain` | 1: r2c3 = 4 |
| #39 | 3 | 58 | `juniorExocet` | 2: r5c6 = 7; r4c4 = 5 |
| #40 | 5 | 56 | `dynamicChain` | 1: r4c3 = 6 |

A step denotes an assignment or a batch of eliminations, not necessarily a new filled cell. The second checkpoints have 58 empty cells (#22) and 57 (#39). The five completed rating-ordered replays match the reference solutions (102, 93, 90, 128 and 117 moves respectively, including the explicit reveals). Earlier repository performance experiments also record the [same distribution of seven explicit reveals](https://github.com/Serpens-HBC672/Sudoku-Research/blob/41ff94132b73eb8a1b778bed5b1a7a6d91f7d7d2/benchmarks/solver-performance/rust-vs-historical-js/report.md) on their separate pinned commit.

The fallback is deliberately distinguishable from a human-style logical move. It uses an exact solution check and reveals a cell; it is not counted as a successful application of a named logical technique. "Needs brute force" in this report means that the tested logical route stalled and an explicitly authorized fallback was required to complete that route. It does not mean that no undiscovered or alternative human deduction exists.

## 6. Sudoku Studio: release and current upstream main

### 6.1 Starting from the original givens

With brute force excluded, the released v3.4.2 and the source-built main show the following observations. Within each version the completed Balanced and AllIn runs produced the same selected steps for the four originals which returned.

| Puzzle | v3.4.2 logical result | Upstream main logical result | Main remaining cells |
| ---: | --- | --- | ---: |
| #21 | No completed analysis; Balanced manually stopped, AllIn timed out at 150 s | Both ordinary profiles timed out at 150 s | Not established in ordinary runs |
| #22 | 1 step: Franken Senior Exocet, then gave up | 2 steps: Franken Senior Exocet, Junior Exocet Incompatible Pair | 60 |
| #24 | 2 steps: Hidden Single (block), Finned Swordfish | Same two steps | 57 |
| #39 | 1 step: Franken Senior Exocet, then gave up | 2 steps: Franken Senior Exocet, Junior Exocet Incompatible Pair | 58 |
| #40 | 5 steps, then gave up | Hidden Single (block) twice, Hidden Pair, Finned X-Wing, Dynamic Contradiction Forcing Chains | 56 |

For #21 a separate diagnostic trace located the long-running search at `BivalueUniversalGraveForcingChainsStepSearcher`. With that searcher additionally excluded from Balanced, main completed four verified moves in approximately 4.8 seconds: Domino Loop, Naked Triple, Naked Single Indirect, Naked Triple. Its resulting grid and all candidate masks exactly matched the native stall. This is an explicitly modified diagnostic configuration, not an ordinary Balanced/AllIn result.

The upstream main paths for #22 and #40 likewise reached exactly the native grid and masks. For #24, main placed r8c3 = 1 and removed digit 9 from four fish victims; Rust had the same digits and additionally removed 1 at r2c6 and 2/9 at r8c6. For #39, upstream's Franken Senior Exocet deleted 9 at r7c8 and 3 at r9c6; its Junior Exocet Incompatible Pair deleted 1 at r8c1. The native grid was the same but also excluded 5 at r1c1. These differences are why the controlled same-state experiment matters: an independent replay can diverge without either engine being incorrect.

As a positive control, the released Sudoku.Core bitwise exact solver completed all five originals with the reference answers. The puzzles are not invalid or beyond the capacity of a general exact solver. The difficulty is in explaining the solutions with the selected techniques.

### 6.2 Starting from the native stalls

The following is the central result.

| Checkpoint | Empty cells | v3.4.2 Balanced / AllIn | Main Balanced / AllIn | Main Pattern Overlay |
| --- | ---: | --- | --- | --- |
| #21, before reveal 1 | 59 | 0 / 0 moves | 0 / 0 moves | 0 |
| #22, before reveal 1 | 60 | 0 / 0 moves | 0 / 0 moves | 0 |
| #22, before reveal 2 | 58 | 0 / 0 moves | 0 / 0 moves | 0 |
| #24, before reveal 1 | 57 | 0 / 0 moves | 0 / 0 moves | 0 |
| #39, before reveal 1 | 58 | 0 / 0 moves | 0 / 0 moves | 0 |
| #39, before reveal 2 | 57 | 0 / 0 moves | 0 / 0 moves | 0 |
| #40, before reveal 1 | 56 | 0 / 0 moves | 0 / 0 moves | 0 |

All 28 analyzer/checkpoint combinations returned `AnalyzerGiveUp`, with no new deduction. The main analyzer's final grid and masks were also checked against the exact inputs. Unlike the original #21 analyzer runs, these checkpoint tests returned rather than being classified as timeouts. The separately tested [Pattern Overlay searcher](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/LastResorts/PatternOverlayStepSearcher.cs) enumerates 46,656 single-digit Sudoku templates and also found no elimination at any checkpoint.

The two second checkpoints contain the respective first reveal already applied. They are independent counterfactual tests of the second stall, not evidence of a fully logical hybrid replay that bypassed both reveals from the original puzzle. The evidence supports the following limited conclusion: switching to the tested upstream analyzers at these native stopping positions did not provide an alternative logical step. It does not eliminate every conceivable chain, technique implementation, option setting or possible ordering.

## 7. The legacy JS solver: impressive completion, misleading semantics

### 7.1 Observed complete replays

| Puzzle | Total legacy steps | Ordinary Nishio | Dynamic Nishio | Final solution |
| ---: | ---: | ---: | ---: | --- |
| #21 | 102 | 11 | 1 | Matches |
| #22 | 138 | 19 | 6 | Matches |
| #24 | 93 | 13 | 2 | Matches |
| #39 | 97 | 14 | 4 | Matches |
| #40 | 101 | 12 | 2 | Matches |
| **Total** | **531** | **69** | **15** | **5/5** |

The archive's 53-key logical chain contains no explicit exact-answer reveal. On its own classification, this looks like a perfect logical result, even where substantially more extensive contemporary engines stop. We reject that interpretation as a sufficient measure of technique fidelity: these are completed traces according to the archive's own taxonomy, not five independently demonstrated standard human-technique solutions.

The direct checkpoint experiments show exactly how the archived solver crosses the boundary:

| Native checkpoint | First legacy deduction | Direct contradiction confirmed | Propagation-core calls in the rerun of the winning assumption |
| --- | --- | --- | ---: |
| #21, first | `dynamicNishioChain`: r1c2 ≠ 4 | Yes | 74 |
| #22, first | `dynamicNishioChain`: r1c1 ≠ 2 | Yes | 250 |
| #22, second | `dynamicNishioChain`: r1c1 ≠ 2 | Yes | 68 |
| #24, first | `dynamicNishioChain`: r1c2 ≠ 2 | Yes | 8 |
| #39, first | `dynamicNishioChain`: r1c1 ≠ 2 | Yes | 277 |
| #39, second | `dynamicNishioChain`: r1c1 ≠ 2 | Yes | 16 |
| #40, first | `dynamicNishioChain`: r1c1 ≠ 2 | Yes | 1 |

Each eliminated candidate was actually present and different from the reference solution; the direct replays returned contradiction without a budget abort. The call counts are for the *successful assumed candidate*, not the full search for a candidate, and not numbers of human reasoning moves. A single call can perform multiple deductions.

### 7.2 What the source actually does

The relevant implementation is preserved in [the archived HTML oracle](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html):

- [`propagateAssumptionCore`](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4131) clones the grid, applies a positive or negative candidate assumption, tracks true/false candidates, and repeatedly applies its supplied technique list while maintaining cell and house masks. It detects contradictions in the hypothetical state.
- [Static propagation](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4374-L4383) invokes Naked Single, Hidden Single and Locked Candidates.
- [Dynamic propagation's technique list](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4384-L4393) adds Naked and Hidden Pairs, Naked and Hidden Triples, X-Wing and Swordfish. These are independent technique finders, not merely individual elementary implication edges in a chain.
- [`makeNestedNishioStep`](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4402) is attached as the final dynamic propagation operation. When the other operations run out of deductions, it enumerates candidates of the hypothetical grid, prioritizing cells with fewer candidates. Each selected candidate is assumed true and a new static propagation run is invoked. If the inner assumption yields a contradiction, it eliminates that candidate inside the outer assumed grid, allowing outer propagation to continue.
- [`DFC_BUDGET`](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4451) permits 6,790 calls to the propagation core for a single dynamic technique search. The outer and inner calls share this budget. Dynamic Unary, Dynamic Nishio and Dynamic Multiple each create their own budget; the Cell and Region variants of Dynamic Multiple share that operation's budget.
- [Proof-detail limits](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L4476) allow a separate dynamic recomputation budget of 800 propagation calls, with a 30-move threshold beyond which detailed branches are not expanded. A valid deduction may therefore be returned when its full detailed derivation is intentionally not rendered.

The critical behavior can be summarized as follows (conceptual pseudocode, not a replacement implementation):

```text
for each outer candidate assumption:
    propagate the hypothetical board using singles, locked candidates,
        pairs, triples and simple fish
    while progress remains possible:
        if those rules stall:
            enumerate candidate assumptions in the hypothetical board
            for each inner assumption, propagate with the static rules
            if an inner assumption contradicts Sudoku constraints:
                delete that inner candidate
                resume the outer propagation
            otherwise stop if nothing else is found
    if the outer assumption contradicts Sudoku constraints:
        infer that the assumption is false
```

The recursion is bounded to one additional assumption layer; the inner propagator does not invoke the dynamic list again. However, the outer hypothetical board can receive multiple such eliminations. This makes `dynamicNishioChain` much more than a conventional bounded set of candidate-to-candidate link rules. It runs a miniature solver inside a hypothetical board and, when stalled, searches further hypotheses inside that same hypothetical board.

The budget history in the source comments is revealing: the earlier limit was 4,000; it was temporarily increased to 40,000 while investigating Platinum Blonde (#23), with a recorded peak of 6,783 propagation calls for one successful dynamic Nishio operation, then reduced to 6,790. This is a historical implementation note, not a new independent measurement of #23 in the five-puzzle study. It indicates that the budget was tuned to obtain a solution on a particular notoriously difficult grid, rather than derived from a formal technique definition. Note that the budget is defined in invocations, not in chain links, so its numerical magnitude cannot be directly compared with a graph's maximum path length.

There is nothing inherently dishonest about bounded contradiction search. A rigorously justified refutation is logically sound. The problem is **classification**: presenting a substantially expanded combination of downstream techniques and nested assumptions as though it were the ordinary technique implied by its name. Our implementation is bounded by an artificial search budget, but the permitted ingredients were not justified as the defining rules of the named chain. The overly generous propagation privileges and the nesting are the substantive objection; the mere presence of a resource limit would not establish a semantic error.

### 7.3 Why native Rust and upstream C# differ

The [current upstream dynamic forcing-chain implementation](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearcherHelpers/DynamicForcingChainsStepSearcherHelper.cs) initializes elementary chaining rules, explores candidate on/off nodes in queues, deduplicates visited nodes, updates a temporary grid to discover valid implications and produces structured binary or multiple-chain conclusions from contradictions and common branch consequences. The inspected `FindDynamicForcingChains` path terminates through its node work queues and contradictions, not through a legacy-style shared budget of arbitrary child-solver invocations. The [general forcing-chain helper](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearcherHelpers/ForcingChainsStepSearcherHelper.cs) uses cached strong/weak links for its static traversal.

The [current Rust forcing-chain implementation](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/native/core/src/techniques/advanced/forcing.rs) is built around 324 exactly-one constraints and candidate-level evidence. Weak links and newly forced surviving candidates, including permitted disjunctions for grouped links, drive propagation. It records causes to distinguish chain, grouped, dynamic and branched evidence. It does not authorize an arbitrary search for further assumptions every time a propagation branch stalls. Both modern implementations can perform sophisticated dynamic and branching inference; neither should be confused with the legacy nested-technique dispatcher on the evidence inspected.

This is the stricter interpretation we want to preserve. It is not a claim that every upstream or current native implementation is infallible, nor that all legitimate forcing-net definitions forbid subsidiary inferences. A particular deduction should be judged against its stated rules and proof structure, rather than its name, the programming language, the number of branches, or the duration of search.

## 8. A proposed term: "rogue techniques" (数独无赖技巧)

For this project, the maintainer proposes the informal term **rogue technique** for a purported Sudoku technique whose implementation, through a mistaken interpretation, an implementation error, or unjustified expansion of its inference rules, acquires solving power outside the mathematical definition it claims to implement.

This is a project-specific critical term, not an established Sudoku taxonomy. It is directed particularly at overly permissive implementations of Forcing Chains, Dynamic Forcing Chains, Nishio and related forcing-net families, where it can be easy to hide significant search under an apparently respectable name.

Three matters must be distinguished:

1. **Soundness:** does the candidate action follow from Sudoku constraints?
2. **Technique fidelity:** does it follow specifically from the permitted inference rules and structural conditions of the named technique?
3. **Search and proof accessibility:** how much work is required to find and explain it? Is a verifiable proof available, or merely a result and a label?

A rogue technique may pass the first test and fail the second. A computationally expensive but faithfully implemented technique is not automatically rogue. Nor does automatic pattern enumeration make a legitimate technique invalid. The name must make the scope of the inference clear. A general exact solver can be extraordinarily efficient and mathematically useful, but it is not a substitute for a faithful implementation of AIC, ALS, XY-Chain or Nishio.

Our own old FC/DFC family is subject to this criticism. Its strongest dynamic variants are better described by a provisional working name such as **computer-oriented nested contradiction search**. This may be an interesting independently specifiable algorithm: fix the permitted primitive rules, the allowed nesting depth, the search and ordering policy, the proof representation, and the handling of resource exhaustion. Then assess its correctness and operational behavior independently of standard technique names or SE-style numerical ratings. The present evidence does not establish novelty or priority; related forms of nested contradiction reasoning may already exist.

We acknowledge the classification mistake and have intentionally separated that implementation from the present native logical registry. The archive remains a useful research artifact, and Claude's substantial contribution to the project's original foundations is not erased by this criticism. It is precisely because we value that work that we should correct its weaknesses rather than defend every historical implementation.

Our considered technical judgment is that the native solver and upstream Sudoku Studio provide a more credible and mature implementation of named human-style techniques than the old web engine. The JS engine's 5/5 here demonstrates the power of its broader search permissions, not a superior catalogue of faithfully implemented techniques. This is a qualitative judgment about semantic fidelity and architecture, not a claim that the modern engines dominate every legacy deduction or every possible benchmark.

## 9. Why this matters for AI-generated Sudoku software

*The following account is the maintainer's recollection of an incident around the middle of 2026, not an experiment reproduced in this report.*

An individual presented a purported state-of-the-art browser Sudoku program generated with Doubao. It registered little more than a dozen techniques and reportedly solved several demanding historical puzzles, including Platinum Blonde, Golden Nugget and AI Escargot, in under 100 ms. The maintainer was skeptical of both its interface design and the alleged sophistication of the engine. The surprising output prompted an inspection with DeepSeek, which initially praised the design and purported advanced techniques. Only after repeated questions did its analysis identify implementations of AIC, ALS and XY-Chain that did not appear to satisfy their claimed definitions. Its account of the final Forcing Nets and Nishio routines was not able to resolve whether the code was genuine named-technique inference, a form of backtracking, or another search procedure.

The original program is no longer available to us. Consequently we cannot verify its timings, examine its code, determine the exact algorithms, or assert that it secretly used backtracking. The account is not proof of a particular defect in every version of Doubao or DeepSeek. What it illustrates is a failure mode that the controlled experiments in this report independently make plausible: a correct result, a seemingly impressive time, a persuasive technique label, and even confident AI-generated praise can coexist with a fundamental failure to verify the actual mathematical definition.

The objection is to the practice of attaching sophisticated labels to code, accepting validation from another model uncritically, and treating unsupported claims of excellence as personal expertise. A polished HTML application and a green result indicator do not constitute algorithm research. It is particularly corrosive in a field where the names of techniques encode precise mathematical structures and where practitioners invest considerable time in establishing correct definitions.

This is the rationale behind the project's deliberately direct [repository description](https://github.com/Serpens-HBC672/Sudoku-Research), including its explicit restrictions on unauthorized AI coding tools such as Doubao and DeepSeek and on invalid issues, low-quality pull requests and unauthorized modifications. The project does not take the position that AI assistance is illegitimate: our own history demonstrates the opposite. It takes the position that no model's output, whether from a weak or powerful model, deserves unconditional trust. Models are tools, not substitutes for studying the subject or taking responsibility for the code one publishes. We expect contributors to demonstrate the relevant invariants, test both positive and negative cases, validate candidate actions and be able to explain a technique's scope.

Boasting about machine-generated output while refusing scrutiny is not expertise. Inflating the apparent capabilities of a solver by abusing technique names is not research progress. Such behavior lowers the signal-to-noise ratio of community discussion and makes genuine work more difficult to discover. We will not accept it as a contribution standard. The same standard applies to our own historical code, which is why this report is openly critical of it.

## 10. Research value and future work

The seven checkpoints below should be preserved as exact research fixtures. A future implementation should aim to derive a valid, independently checkable deduction from them using a precisely defined pattern or inference system, not to make the completion meter turn green at any cost. A new rule needs an explicit definition, positive and negative test cases, candidate-level proof data and a clearly distinguished place in the solver's taxonomy. It should neither silently fetch the known solution nor delegate an arbitrary amount of nested search to another technique while retaining an inaccurate name.

The five cases are valuable because multiple competent implementations encounter essentially the same difficulty boundary. The source comparison also demonstrates where a broader search can cross it. That combination makes the cases particularly useful for testing future pattern coverage, stronger but faithfully specified chains, and the limits of human-readable proof construction. Neither the observed stalls nor the historical 10.6 scores establish an absolute world ranking. They establish concrete, reproducible challenges for the tested solvers.

Our intent is to expand the native catalogue through careful study of published definitions and high-quality upstream implementations, including Sudoku Studio, with appropriate attribution. If a new computer-oriented search strategy merits inclusion as such, it should be independently documented, tested, and explicitly opted into. There is no obligation to place it inside the logical chain solely to increase the completion rate.

### Reproduction and further reading

- [Native logical regression and reproduction instructions](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/%E9%80%BB%E8%BE%91%E5%9F%BA%E5%87%86.md); from the pinned checkout's `native/`, run `cargo run --locked -p sudoku-core --example logic_benchmark`. The JSON lines include the first five checkpoint states.
- [Native registry](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/native/core/src/techniques/mod.rs) and [candidate-level forcing chains](https://github.com/Serpens-HBC672/Sudoku-Research/blob/74ed920dd76220ce729a43c709dd76c84e9bfeba/native/core/src/techniques/advanced/forcing.rs).
- [Sudoku Studio v3.4.2 release](https://github.com/kyoyama-kazusa/Sudoku/releases/tag/v3.4.2); [exact upstream source snapshot](https://github.com/kyoyama-kazusa/Sudoku/commit/af01a1a7c35649b0e4a439d3be735c113ea20fd4). Use the released or pinned-source Sudoku.Analytics library and its Analyzer.Balanced/AllIn profiles as described in Section 4, not a GUI automation substitute.
- [Archived original web source](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html); [archived oracle loader](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/tests/load-oracle.mjs); [trace-generation harness](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/benchmark/generate-oracle-traces.mjs). For the legacy same-state test, enumerate `techniqueKeys()` with `findTechniqueFromMasks` and use the corresponding assumption propagation function. The historical and current project benchmark documents are separate experiments and must not be conflated with this study.
- The input and reference solution strings above, the exact state snapshots below, the step counts and the pinned versions give a concrete basis for independent reproduction. This report publishes the checkpoint inputs and measured outcomes, not a claim that the temporary cross-language test harness is part of the repository or that every possible analyzer option was exhausted.

## Appendix A. Exact native test checkpoints

Every grid is encoded in row-major order. For each corresponding element of the 81-entry decimal mask matrix, bit `d - 1` represents candidate digit `d`. A filled cell has mask zero. The original givens are listed in Section 3; cells filled later must be kept distinct from givens when importing the states. The second-stall states are post-first-reveal, as described in Section 6.2.

### #21 — first stall

Grid: `100000002090400050006000700050903000000074000000850040700000600030009080002000001`

Row-major candidate masks (decimal):

```text
  0 200 156 116 388 240 396 292   0
134   0 196   0  35  99 133   0 164
156 138   0  23 388 147   0 261 396
170   0 201   0  35   0 131  99 224
388  35 388  35   0   0 404  35 404
294  99 325   0   0  35 263   0 356
  0 137 408  23 140 147   0 262 284
 56   0  25  99  35   0  26   0  88
408 168   0 116 140 240 284 324   0
```

### #22 — first stall

Grid: `000000039000010005003005800008009006070020000100400000009008050020000600400700000`

Row-major candidate masks (decimal):

```text
242 185 123 162 232 106  11   0   0
482 424 106 422   0 110  74 106   0
354 297   0 290 360   0   0 107  75
 22  28   0  21  84   0  95  75   0
308   0  56 181   0  37 285 393 141
  0 308  50   0 244 100 342 450 198
100  37   0  39  44   0  79   0  75
212   0  81 277 284  13   0 457 205
  0 181  49   0 308  39 263 387 135
```

### #22 — second stall (after one explicit reveal)

Grid: `000800039000010005003005800008009006070020000100480000009008050020000600400700000`

Row-major candidate masks (decimal):

```text
114  57 123   0 104 106  11   0   0
482 424 106 294   0 110  74 106   0
354 297   0 290 360   0   0 107  75
 22  28   0  21  84   0  95  75   0
308   0  56  53   0  37 285 393 141
  0 308  50   0   0 100 342 322  70
100  37   0  39  44   0  79   0  75
212   0  81 277 284  13   0 457 205
  0 181  49   0 308  39 263 387 135
```

### #24 — first stall

Grid: `100007090030020008009600500005300900010080002600004000300000010041000007007000300`

Row-major candidate masks (decimal):

```text
  0 178 170 152  28   0  42   0  44
 88   0  40 281   0 272 105 104   0
202 194   0   0  13 133   0  78  13
202 194   0   0  97  35   0 232  41
328   0  12 336   0 304 104 124   0
  0 450 134 339 337   0 193 212  21
  0 434 162 218 376 178 170   0 312
402   0   0 402 308 180 162 178   0
402 434   0 155 313 179   0 186 312
```

### #39 — first stall

Grid: `003006080000100206000070004009008060030040001070200000300005000005000600980000050`

Row-major candidate masks (decimal):

```text
 75 283   0 280 274   0 337   0 336
216 280 200   0 404 268   0 324   0
179 307 163 404   0 262 277 261   0
 27  27   0  84  21   0  92   0  86
178   0 162 368   0 320 464 322   0
185   0 169   0 309 261 412 268 404
  0  43 107 488 419   0 457  75 450
 74  11   0 460 391 335   0 335 454
  0   0 107 108  39  75  77   0  70
```

### #39 — second stall (after one explicit reveal)

Grid: `003006080000100206000070004009008060030047001070200000300005000005000600980000050`

Row-major candidate masks (decimal):

```text
 75 283   0 280 274   0 337   0 336
216 280 200   0 404 268   0 324   0
179 307 163 404   0 262 277 261   0
 27  27   0  20  21   0  92   0  86
178   0 162 304   0   0 400 258   0
185   0 169   0 309 261 412 268 404
  0  43 107 488 419   0 457  74 450
 74  11   0 460 391 271   0 335 454
  0   0 107 108  39  11  77   0  70
```

### #40 — first stall

Grid: `005300000800050020070010500400005300010073006003200080060500009004000030000009700`

Row-major candidate masks (decimal):

```text
291 266   0   0 426 234 425 353 201
  0 268 289 360   0 104 297   0  77
294   0 290 424   0 170   0 296 140
  0 386  96 417 416   0   0 321  67
274   0 386 392   0   0 266 280   0
 96 272   0   0 296  41 265   0  89
 71   0 195   0 142 203 139   9   0
339 402   0 225 162 227 163   0 147
 23 134 131 169 174   0   0  57 155
```

---

*Credit: Sudoku Studio and its source repository are maintained by kyoyama-kazusa. The archived Sudoku-Research web solver was developed by the maintainer with substantial assistance from Claude. The current comparison was conducted with AI assistance using pinned source code and actual algorithm executions. Neither a model's confidence nor this report's existence replaces independent verification.*
