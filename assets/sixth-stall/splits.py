"""Check the frozen position with exact-one constraints and at most two assumptions."""
from pathlib import Path

cells = Path(__file__).with_name("stall.txt").read_text().split()
assert len(cells) == 81
# Each candidate is a row of the Sudoku exact-cover matrix. Each bit in
# a constraint mask is one possible witness for that constraint.
groups = [0] * 324
names = []
cell_indices = []
for i, cell in enumerate(cells):
    r, c = divmod(i, 9)
    for digit in cell.strip("="):
        d = int(digit) - 1
        bit = 1 << len(names)
        cell_indices.append(i)
        names.append(f"r{r+1}c{c+1}={digit}")
        for unit in (i, 81 + 9*r + d, 162 + 9*c + d, 243 + 9*(3*(r//3) + c//3) + d):
            groups[unit] |= bit


def bits(mask):
    while mask:
        yield mask & -mask
        mask &= mask - 1


def name(bit):
    return names[bit.bit_length() - 1]


peers = {bit: 0 for bit in bits((1 << len(names)) - 1)}
for group in groups:
    for bit in bits(group):
        peers[bit] |= group ^ bit


def propagate(state, choice, trace=None):
    """Discard satisfied constraints, then force the first singleton until stable."""
    while True:
        if trace is not None:
            trace.append(name(choice))
        state = [g & ~peers[choice] for g in state if not g & choice]
        if 0 in state:
            return None
        choice = next((g for g in state if g.bit_count() == 1), None)
        if choice is None:
            return state


# The input has no unplaced singles. The only singleton constraints are givens.
assert all((g.bit_count() == 1) == cells[i].startswith("=") for i, g in enumerate(groups[:81]))
start = [g for g in groups if g.bit_count() > 1]
assert sum(g.bit_count() for g in groups[:81] if g.bit_count() > 1) == 214
assert all(not peers[g] & h for g in groups if g.bit_count() == 1 for h in groups)
found = []
for i, group in enumerate(groups[:81]):
    if cells[i].startswith("="):
        continue
    for first in bits(group):
        remaining = propagate(start, first)
        assert remaining is not None, name(first)
        # Candidates are indexed in cell order. Only cell constraints
        # have both endpoints in one cell when at least two witnesses remain.
        for split in remaining:
            index = (split & -split).bit_length() - 1
            if cell_indices[index] != cell_indices[split.bit_length() - 1]:
                continue
            if all(propagate(remaining, b) is None for b in bits(split)):
                found.append(name(first))
                print(name(first), "refuted by", " / ".join(map(name, bits(split))))
                if name(first) == "r4c2=2":
                    prefix = []
                    propagate(start, first, prefix)
                    print("  shared:", *prefix)
                    for b in bits(split):
                        trace = []
                        assert propagate(remaining, b, trace) is None
                        print("  branch:", *trace, "-> empty constraint")
                break
assert found == ["r1c5=4", "r3c5=4", "r4c2=2", "r4c9=1",
                 "r6c3=1", "r6c8=2", "r8c3=6", "r8c6=9"]
