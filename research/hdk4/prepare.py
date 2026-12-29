"""Select only the frozen record numbers from the public Set 4 volumes."""
import hashlib
import json
from pathlib import Path
import sys

groups = json.loads(Path("samples.json").read_text())
assert list(map(len, groups)) == [1266, 1500, 1500, 2000, 3287, 408, 36, 3, 5000]
order = list(dict.fromkeys(i for group in reversed(groups[:8]) for i in group))
assert len(order) == 10000
order = list(dict.fromkeys(order + groups[8]))
assert len(order) == 14944
wanted = set(order)
puzzles = {}
digest = hashlib.sha256()
number = 0
for part in sorted(Path("../../assets/tdoku/data").glob("puzzles4_*/part-*")):
    raw = part.read_bytes()
    digest.update(raw)
    for line in raw.splitlines():
        if not line or line.startswith(b"#"):
            continue
        number += 1
        if number in wanted:
            puzzles[number] = line.decode("ascii").replace(".", "0")
assert number == 2086546 and puzzles.keys() == wanted
assert digest.hexdigest() == "f8a98d5dff6ca4c61a9a5b7483b876c6f2a33f0c944e0f03b220c9a98b107230"
for lane in range(4):
    selection = order[int(sys.argv[1]) + 20*lane::80]
    Path(f"{lane}.txt").write_text("".join(f"{i} {puzzles[i]}\n" for i in selection))
