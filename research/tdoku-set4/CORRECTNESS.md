# Can a correct answer conceal a faulty rule?

[Study](RESEARCH.md) · [Reproduction](README.md) · [832 rejection states](data/rejected.csv)

## A counterexample before the first move

Load Set 4 **#190041** in the released Studio 3.4.2 analyzer with our [AllIn settings](../ss4-342/README.md).

```text
980700600
500600400
000080095
700400900
030000000
009002001
100007060
005046100
000100009
```

The first proposal, Junior Exocet Adjacent Target, would remove **9 from r8c2** and **5 from r7c7**. Both digits are required in the only completion. No earlier solver move could have damaged this position. Set 4 **#1968703** offers the same advantage for reproducing Junior Exocet Mirror Sync. Its first proposal conflicts with **r4c2 = 1** and **r9c1 = 7**.

The official Windows distribution supplied the analysis libraries. We exercised those binaries through a separate Linux harness. We did not automate the Windows UI. Studio reported a wrong step and stopped. Our independent check agreed. This is a release-quality defect in the tested inference path even though the application protected the board. An invalid first move on a unique puzzle is a regression test a release should have to pass.

## How far does the evidence reach?

| Emitted label | Rejected puzzles | Earliest example here | Successful Studio paths using label | Of those, Rust needed help |
|---|---:|---|---:|---:|
| JuniorExocetAdjacentTarget | 730 | #190041, step 1 | 464 | 283 |
| JuniorExocetMirrorSync | 92 | #1968703, step 1 | 603 | 30 |
| WeakExocetAdjacentTarget | 7 | #723148, step 2 | 34 | 28 |
| MutantSeniorExocetLockedMember | 2 | #107105, step 3 | 42 | 41 |
| FrankenSeniorExocetLockedMember | 1 | #397017, step 14 | 124 | 106 |
| **Distinct puzzles per column** | **832** | | **1,251** | **477** |

The first two examples require only the givens. For the other three, start from the recorded masks to separate the proposed inference from the history leading to it. Each rejected puzzle contributes one terminal label. Successful paths can use several. Counts do not establish five independent code defects, and these labels alone do not identify a faulty branch or disprove an entire Exocet theorem.

![Share of successful Studio traces using the five labels](figures/exposure.svg)

Across 7,038 completed paths, **1,281 accepted steps on 1,251 puzzles** carried at least one of these labels. In 69 paths the first step already carried one. Check the split before attributing Studio's lead to these rules.

- **774 of 1,114** shared successes used a flagged label in Studio. Rust supplies another successful route for these puzzles.
- **477 of 5,924** Studio successes beyond Rust used a flagged label. This includes 36 where the label appears on step one.
- **5,447** of Studio's exclusive successes had no such top-level label. The five labels cannot explain most of that lead by direct participation.

Quarantining all 1,251 paths leaves 5,787 observed successes for review outside the screen. That number is neither an ablation result nor a certified count of valid proofs. A flagged rule may have an entirely sound application on a different grid. Conversely, a chain may depend on internal reasoning that its top-level label never exposes. A solution check can detect a false conclusion but cannot show that the given premises imply a true one.

## The hundred-rule experiment

Imagine an engine with a hundred unsound rules. Each proposes a deletion. A private copy of the solution silently vetoes every proposal that would remove a required digit. The engine asks the next rule until one passes. With enough proposals it can delete many candidates, print impeccable final grids and publish a perfect record of accepted conclusions. Some of its apparent expertise comes from the answer key deciding which rule may speak.

Three engineering choices have different evidential consequences.

1. **Audit after selection.** An independent checker evaluates a recorded move. It can refute a conclusion and preserve a counterexample.
2. **Stop on conflict.** A guard prevents damage, records the proposal and ends the attempt. Count that outcome separately from exhaustion and success.
3. **Silently try another proposal.** Now the solution can change the path. Report the intervention count, rerun without that feedback and show whether the path survives.

The [Studio analyzer](https://github.com/kyoyama-kazusa/Sudoku/blob/7e3ebca04dda472fded241183c2dc66962ebc566/src/Sudoku.Analytics/Analytics/Analyzer.cs#L247-L248) reports WrongStep. The 832 rejections illustrate the second policy. The third policy describes a real issue to test in **our own archived web solver**, whose Exocet validator can veto proposals. The [three-case replay](CHALLENGES.md) measures those vetoes and removes that feedback entirely.

Rust also knows a reference answer. In the measured [strict search](https://github.com/Serpens-HBC672/Sudoku-Research/blob/b31cc6d8a268ab9c02df20fff90a05174f1f3d22/native/core/src/techniques/mod.rs#L788-L803), a finder receives the board. An invalid selected move propagates an error. Only a separate, explicitly counted reveal may supply a digit after exhaustion. All 2,086,546 replays completed with the answer retained at every accepted step. HoDoKu's 19,948 observed moves per release also passed the snapshot checks. The engines had different opportunities to fail. Zero observed conflicts cannot certify the soundness of every searcher.

## What we would require before porting a flagged rule

A pioneering implementation gives the community testable ideas and, in Studio's case, unusually useful diagnostics. That makes the following work possible.

- Reproduce from a candidate snapshot and identify the precise unsupported inference. Pin both the release and any development build before comparing them. No conclusion here applies automatically to a later commit.
- Make the smallest failing state a regression fixture, along with a valid neighboring case, transpose and digit permutation. Keep the guard enabled as a safety measure.
- Disable the suspect generation branches **before selection** and rerun from the givens. Start with 1,251 flagged successes and 832 rejections. Then run the full paired set to detect changes to ordering, embedded uses and timeouts. Keep all non-target settings fixed. Track lost successes, recovered successes, new errors and alternate paths independently.
- For any remaining disputed step, publish the local premises and a replayable inference. Test the smallest unit that makes the claim. An independent exact solver can refute a proposed deletion, but knowing the completed grid does not reconstruct the human argument.

Until then we would withhold the implicated implementations from the production Rust engine. A corrected, independently justified version can earn inclusion. The same standard applies to our own techniques, including the legacy dynamic chains.

## Recheck the conflicts locally

The CSV encodes each pre-step board as 81 three-digit hex values in row-major order. Values 1–511 are candidate masks with bit zero for digit 1. Larger values encode 512 plus the placed digit. In the conflicts column, `r8c2=9` means the rejected deletion would erase the required 9. Only conflicting actions are listed. The full proposal remains in the original artifact.

From this directory run the following commands with Python assertions enabled.

```sh
tmp=$(mktemp -d)
cc -O2 ../ss4-342/verify.c -o "$tmp/verify"
python3 scripts/cases.py --rejected | "$tmp/verify" | python3 scripts/conflicts.py
python3 scripts/cases.py 190041 1968703 | "$tmp/verify"
```

This checks uniqueness, every pre-step cell against the solution and every listed conflict against the active candidate mask. Rebuilding from the original Studio ZIP additionally checks membership in the emitted proposal.
