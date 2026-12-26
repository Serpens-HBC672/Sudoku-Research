"""Compare reports by puzzle, rejecting mismatched samples."""
import csv
import sys
from collections import Counter


def read(path):
    counts = {}
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            key = row["puzzle"]
            if key in counts:
                raise ValueError("duplicate puzzle")
            counts[key] = int(row["fallbacks"])
    return counts


old, new = map(read, sys.argv[1:])
if not old or old.keys() != new.keys():
    raise ValueError("expected identical nonempty puzzle sets")
writer = csv.writer(sys.stdout)
writer.writerow(["puzzle", "old", "new", "change"])
stats = Counter()
for grid, a in old.items():
    b = new[grid]
    if a == b:
        continue
    if not b:
        change = "newly_solved"
    elif not a:
        change = "lost_logic_solve"
    else:
        change = "fewer_reveals" if b < a else "more_reveals"
    writer.writerow([grid, a, b, change])
    stats[change] += 1
print(dict(stats), file=sys.stderr)
