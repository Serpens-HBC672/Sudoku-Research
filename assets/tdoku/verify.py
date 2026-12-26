"""Verify extracted Tdoku streams and report exact overlaps, including set 2."""
from collections import Counter
from hashlib import sha256
from itertools import combinations
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent


def records(path, expected):
    digest = sha256()
    parts = sorted(path.glob("part-*")) if path.is_dir() else [path]
    for part in parts:
        with part.open("rb") as source:
            for line in source:
                digest.update(line)
                puzzle = line.strip().replace(b"0", b".")
                if not puzzle or puzzle.startswith(b"#"):
                    continue
                if not re.fullmatch(rb"[.1-9]{81}", puzzle):
                    raise ValueError(f"Bad record in {part}")
                yield puzzle
    if digest.hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {path}")


def main():
    membership = {}
    for entry in (ROOT / "SHA256SUMS").read_text().splitlines():
        expected, name = entry.split(maxsplit=1)
        path = ROOT / name
        index = 2 if path.name == "puzzles.txt" else int(path.name[7])
        bit = 1 << index
        count = repeats = 0
        for puzzle in records(path, expected):
            mask = membership.get(puzzle, 0)
            if mask & bit:
                repeats += 1
            membership[puzzle] = mask | bit
            count += 1
        print(index, count, "records,", repeats, "repeated rows")
    print(len(membership), "distinct puzzles")
    masks = Counter(membership.values())
    for a, b in combinations(range(9), 2):
        pair = (1 << a) | (1 << b)
        shared = sum(n for mask, n in masks.items() if mask & pair == pair)
        if shared:
            print(a, b, "shared:", shared)


if __name__ == "__main__":
    main()
