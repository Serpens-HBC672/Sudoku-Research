# Tdoku Set 4 · Evidence and reproduction

[Study](RESEARCH.md) · [Correctness review](CORRECTNESS.md) · [Challenges and legacy replay](CHALLENGES.md)

## What the experiment covers

The [asset ledger](../../assets/tdoku/README.md) gives Set 6 priority over 5, then 4. The original May 2019 collection contained 2,135,371 records. Removing 48,825 exact overlaps left **2,086,546**. A record number is the one-based ordinal among non-empty, non-comment lines in sorted volume order, before shuffling. A dot and a zero represent the same blank. No geometric or digit symmetry reduction was applied.

| Run | Code | What ran |
|---|---|---|
| [Rust](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/52078258561) | [b31cc6d8](https://github.com/Serpens-HBC672/Sudoku-Research/tree/b31cc6d8a268ab9c02df20fff90a05174f1f3d22) | Full census, 200 shards, at most 20 jobs in parallel |
| [HoDoKu 2.3.0](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/52434410484) | [534efc9f](https://github.com/Serpens-HBC672/Sudoku-Research/tree/534efc9f50c432213c927688d8e7b34840d6b924) | PseudoFish release, 20 jobs × 4 JVMs |
| [HoDoKu 2.6.0](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/52446996605) | [d1cdb462](https://github.com/Serpens-HBC672/Sudoku-Research/tree/d1cdb4628477f58b2170d2bc2a45ebde504ee81a) | wyzelli release, same driver and inputs |
| [Studio 3.4.2](https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/52451283888) | [051c3fba](https://github.com/Serpens-HBC672/Sudoku-Research/tree/051c3fba4288d5f5ec4c72162ca5fee71561bf59) | AllIn, 200 shards, at most 20 jobs × 4 lanes |

**Rust.** The [driver](../../native/core/examples/research.rs) checks uniqueness with Tdoku. It requests the first deduction from the registered order with brute force removed. On an empty result it records the grid and masks and requests a single explicit reveal, then resumes deduction. It checks every resulting state against the answer. The timer starts after initial setup and includes the loop, checks and reveals through completion. The SE 12.00 sentinel is cross-checked against the reveal count. We count reveals directly.

**HoDoKu.** The [driver](../hdk4/Batch.java) enables every configured solver step except brute force and incomplete, including the Give Up sentinel. It permits overlapping ALSs and ALS tabling, removes the chain length restriction, and sets lookahead to 20, table size to 5,000 and Kraken bounds to type 2 and size 4. Other release limits remain. Each JVM processes multiple puzzles. Timing covers hint requests, application and snapshots. The watchdog is 180 seconds. This tests the enhanced hint path, with no claim to exhaust all possible parameter choices. See the [paired design](../hdk4/README.md).

**Studio.** The [harness](../ss4-342/Program.cs) loads unmodified managed libraries from the official Windows release on Linux under .NET 9.0.23. It removes exactly the explicit brute-force searcher, turns off random choice and full application, and retains AllIn defaults otherwise. Each puzzle launches a fresh process. The independent [exact-cover verifier](../ss4-342/verify.c) runs before the wall timer. Internal timing includes step emission and replay. The [worker](../ss4-342/worker.py) audits actions, snapshot continuity, candidate monotonicity and agreement with a unique solution. Cancellation at 600 seconds and process termination at 630 seconds have distinct outcomes. Each of the 200 shards passed a separate 51-step easy control. See [release provenance](../ss4-342/README.md).

## Sampling and inference

Within each Rust reveal count k, take the lowest SHA-256 digests of ASCII strings `42/k/id` using decimal integers. For the supplement use k = 8 among records with zero deductions before the first reveal. [Frozen IDs](../hdk4/samples.json) contain eight primary arrays and the supplement. The stratum sample sizes were 1,266, 1,500, 1,500, 2,000, 3,287, 408, 36 and 3. All records with four or more reveals were included. The primary 10,000 and supplemental 5,000 share 56 records. Each engine processed each distinct input once in its final dataset.

Only the primary draw enters the projection. With population size N, stratum size Nₖ, draw size nₖ and observed Studio completion fraction pₖ, estimate coverage by the sum of (Nₖ/N) pₖ. The estimated variance sums (Nₖ/N)² (1 − nₖ/Nₖ) pₖ (1 − pₖ) / (nₖ − 1). Multiply its square root by 1.96 for the approximate 95% margin. This treats hash ranks as random draws without replacement. It captures sampling variation conditional on the frozen configuration and outcomes. It cannot cover time-limit variability, implementation defects or selection of the corpus. An all-zero sample for HoDoKu does not justify a zero-width interval.

## Recompute from the repository

Run from this directory with Python 3.11+ and assertions enabled. These commands need no network or new Actions run.

```sh
sha256sum -c SHA256SUMS
python3 scripts/analyze.py
python3 scripts/cases.py --all | python3 scripts/openings.py
python3 scripts/figures.py
```

The [census](data/census.csv) uses integer microseconds and raw project score weights. Divide logical SE and SE sum by 100. Cumulative YZF and HoDoKu weights follow the project registry. They are local ratings. Sums include reveals. In [techniques.csv](data/techniques.csv), the prefix includes every step of a no-reveal solution and stops just before the first reveal otherwise. The last column counts the last deduction immediately preceding that first reveal. [rust.json](data/rust.json) records the run manifest and example maxima among no-reveal solves, breaking ties by lowest ID.

In [paired.csv](data/paired.csv), Rust steps stop before the first reveal. HDK counts are common to both versions. Studio flags are distinct accepted top-level technique labels within a trace, listed only for labels that also produced a rejected step somewhere in the run. A blank internal timer indicates missing terminal telemetry. A relation compares the other engine against Rust at its first stop or final solution. On identical filled grids, `rust` or `other` means a strict subset of remaining candidates across all cells, `mixed` means incomparable, and `equal` means identical. Different grids and abnormal Studio endings are kept separate. The [rejections](data/rejected.csv) preserve the pre-step state and the conflicting subset of proposed actions.

The [run intervals](data/runs.json) use GitHub run start and update timestamps in UTC. [Job intervals](data/jobs.csv) include completed jobs with actual endpoints, including failures. Retry listings inherited earlier jobs and included four open-ended entries for the retried shard. We counted only complete intervals starting within each attempt, once per job name. Sum job intervals for runner occupancy and run intervals for elapsed time excluding waits between runs. GitHub billing, CPU seconds, local work and the new WASM replays are outside this accounting.

## Rebuild from original artifacts

While retained, download the four combined ZIPs by the IDs in [artifacts.json](data/artifacts.json). A GitHub login with artifact read access is required. Keep downloads outside version control. Use each recorded name plus `.zip` in a single directory. Then run the following command from this directory.

```sh
python3 scripts/rebuild.py /path/to/archives
sha256sum -c SHA256SUMS
```

The script verifies each archive digest, streams the 3.4 GB uncompressed Rust trace, checks both HDK paths step by step, joins the Studio records by ID, checks the recorded audit outcomes and reconstructs the tables. It relies on the original worker for the full Studio step audit. The retained tables support recomputing the reported summaries after Actions retention expires. Reconstructing arbitrary intermediate moves still requires the original archives or rerunning the pinned software. The independent [legacy test](CHALLENGES.md) needs the old HTML, no Actions artifacts.
