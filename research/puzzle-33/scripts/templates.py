"""Check four-digit partial placements without consulting a solution."""

import itertools

puzzle = (
    "980760500004000070000003009600009000030080000007200050020000010005000407000100205"
)


def unit(i):
    return i // 9, i % 9, i // 27 * 3 + i % 9 // 3


def sees(i, j):
    return any(a == b for a, b in zip(unit(i), unit(j)))


C = {
    i: set("123456789") - {d for j, d in enumerate(puzzle) if sees(i, j)}
    for i, c in enumerate(puzzle)
    if c == "0"
}


def rc(i):
    return f"r{i//9+1}c{i%9+1}"


D = "3689"
locked = {i for i in C if C[i] <= set(D)}
print("locked", list(map(rc, sorted(locked))))


def masks(d):
    opts = [
        [i for i in range(r * 9, r * 9 + 9) if puzzle[i] == d or d in C.get(i, ())]
        for r in range(9)
    ]
    for group in itertools.product(*opts):
        if all(len(set(x)) == 9 for x in zip(*(unit(i) for i in group))):
            yield sum(1 << i for i in group)


T = {d: list(masks(d)) for d in "123456789"}
print("templates", [(d, len(T[d])) for d in D])
L = sum(1 << i for i in locked)


def enumerate_masks(ds, M=0):
    if not ds:
        yield ()
        return
    for m in T[ds[0]]:
        if not M & m:
            for rest in enumerate_masks(ds[1:], M | m):
                yield (m,) + rest


joint = list(enumerate_masks(D))
assert [len(T[d]) for d in D] == [36, 44, 40, 11]
assert len(joint) == 69 and len(locked) == 7
target = 1 << 73  # r9c2
(witness,) = [t for t in joint if t[-1] & target]
assert [i for i in locked if not (sum(witness) >> i) & 1] == [56]
print("disjoint:", len(joint), "only witness for r9c2=9, rows 7-9:")
for d, m in zip(D, witness):
    print(d, [rc(i) for i in range(54, 81) if m >> i & 1])
# Disjoint masks make addition equal to bitwise union.
out = [t for t in joint if sum(t) & L == L]
assert len(out) == 43
assert out == [t for t in joint if sum(t) & (1 << 56)]
excluded = [
    (rc(i), d)
    for i in C
    for j, d in enumerate(D)
    if d in C[i] and all(not (x[j] >> i & 1) for x in out)
]
assert len(excluded) == 9 and ("r9c2", "9") in excluded
print("covered:", len(out), "excluded:", excluded)


# Control for the choice of digits. Never feed deletions back into the grid.
def scan(group):
    required = sum(1 << i for i in C if C[i].issubset(group))
    support = [0] * len(group)
    count = 0
    for combo in enumerate_masks(group):
        if sum(combo) & required != required:
            continue
        count += 1
        for j, mask in enumerate(combo):
            support[j] |= mask
    assert count > 0
    lost = {
        (rc(i), d)
        for j, d in enumerate(group)
        for i in C
        if d in C[i] and not (support[j] >> i & 1)
    }
    return count, lost


for size in range(1, 5):
    groups = list(itertools.combinations(T, size))
    hits = {}
    for group in groups:
        count, lost = scan(group)
        if lost:
            hits["".join(group)] = (count, lost)
    print("digits:", size, "groups:", len(groups), "productive:", list(hits))
    assert hits == ({D: (43, set(excluded))} if size == 4 else {})
