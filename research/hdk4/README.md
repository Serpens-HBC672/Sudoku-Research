# Set 4 HoDoKu 2.6.0 comparison

This repeat uses the exact frozen 14,944 distinct Set 4 record IDs from the 2.3.0 experiment (run 52434410484, branch `Codex/set4-hodoku`, commit `534efc9f50c432213c927688d8e7b34840d6b924`). The sample file, preparation script, Java driver and watchdog are byte-for-byte unchanged. No brute force or incomplete step. Dataset contents are verified against their original pinned SHA-256 by prepare.py.

Version: [wyzelli/HoDoKu 2.6.0](https://github.com/wyzelli/HoDoKu/releases/tag/2.6.0), the latest stable release at the time of this experiment. Official HoDoKu.jar SHA-256: `4a5f1d62330052f412493055e51327cbd16eff7d1c6a9a3a208bd470fea8f4ff`. Every runner verifies the digest. Twenty shards with four single-worker JVMs each; 180-second per-puzzle watchdog and identical enabled searchers and bounds. A separate easy-puzzle positive control runs before sampling and is excluded from results.

Frozen input record IDs in samples.json, one array per Rust reveal count (0 through 7), followed by the independent zero-step sample. From Sudoku Research run 52078258561, take the lowest SHA-256 hashes of ASCII strings `42/k/id` per group, using k=8 for zero-step. Sample sizes are checked in prepare.py. Overlap is solved once. The same 14,944 unique puzzles were separately checked for uniqueness with Tdoku before dispatch. The Java driver receives no solution. The public JAR is downloaded on each runner and checked against the pinned hash.

Twenty jobs each run four single-worker JVMs. A 180-second per-puzzle watchdog records a separate timeout and restarts the JVM. No brute force or incomplete step. See Batch.java for search bounds. Each returned action includes a snapshot of 81 three-hex-digit values (1–511 candidate mask, 512 + digit for a placement). Timing includes snapshot capture. A completed job certifies output coverage only. Validate the snapshots separately before drawing conclusions.


Original 2.3.0 artifact: https://github.com/Serpens-HBC672/Sudoku-Research/actions/runs/52434410484/artifacts/18107558854. Compare status, timings and exact technique/snapshot traces per ID. Passing coverage alone is not proof of deduction correctness.
