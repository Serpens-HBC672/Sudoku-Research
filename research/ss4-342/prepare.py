"""Prepare the identical frozen HDK sample in 200 shards, four lanes each."""
import hashlib
import json
from pathlib import Path
import sys

root = Path.cwd()
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
groups = json.loads((root / "research/hdk4/samples.json").read_text())
assert list(map(len, groups)) == [1266, 1500, 1500, 2000, 3287, 408, 36, 3, 5000]
order = list(dict.fromkeys(i for group in reversed(groups[:8]) for i in group))
assert len(order) == 10000
order = list(dict.fromkeys(order + groups[8]))
assert len(order) == 14944
wanted = set(order)
puzzles = {}
digest = hashlib.sha256()
number = 0
for part in sorted((root / "assets/tdoku/data").glob("puzzles4_*/part-*")):
    raw = part.read_bytes()
    digest.update(raw)
    for line in raw.splitlines():
        if not line or line.startswith(b"#"):
            continue
        number += 1
        if number in wanted:
            puzzle = line.decode("ascii").replace(".", "0")
            assert len(puzzle) == 81 and puzzle.isascii() and puzzle.isdigit()
            puzzles[number] = puzzle
assert number == 2086546 and puzzles.keys() == wanted
assert digest.hexdigest() == "f8a98d5dff6ca4c61a9a5b7483b876c6f2a33f0c944e0f03b220c9a98b107230"
assert len(set(puzzles.values())) == len(puzzles)
for shard in range(200):
    for lane in range(4):
        ids = order[shard + 200 * lane :: 800]
        (out / f"{shard}-{lane}.txt").write_text("".join(f"{i} {puzzles[i]}\n" for i in ids))
(out / "frozen.json").write_text(json.dumps({"dataset_sha256": digest.hexdigest(), "ids": sorted(wanted), "groups": groups}))
print("Frozen paired sample", len(wanted), "shards", 200, "lanes", 4, "dataset digest", digest.hexdigest())
