"""Independent rule checker for the fixed #33 submission.

Read step arrays as JSON by the original JS line numbers. The opening,
assumptions, contradictions and commitments are transcribed independently.
C is the main board. Other boards are disposable hypothesis copies.
"""

import json
import collections
from pathlib import Path

if not __debug__:
    raise RuntimeError("Assertions required")
src = (
    (Path(__file__).resolve().parents[1] / "submission" / "verify_puzzle33_complete.js")
    .read_text(encoding="utf8")
    .splitlines()
)
puzzle = (
    "980760500004000070000003009600009000030080000007200050020000010005000407000100205"
)
D = set(range(1, 10))
U = collections.defaultdict(set)
C = {}
for i in range(81):
    r, c = divmod(i, 9)
    p = f"r{r+1}c{c+1}"
    C[p] = D.copy()
    for u in (p[:2], p[2:], f"b{r//3*3+c//3+1}"):
        U[u].add(p)
peers = {p: set.union(*(s for s in U.values() if p in s)) - {p} for p in C}
assigned = []
branch = []


def place(B, p, d):
    (assigned if B is C else branch).append((p, d))
    assert d in B[p]

    for q in peers[p]:
        if q in B:
            B[q].discard(d)
    del B[p]


for p, d in zip(list(C), puzzle):
    if int(d):
        place(C, p, int(d))


def cp(B):
    return {p: s.copy() for p, s in B.items()}


def pos(B, u, d):
    return {p for p in U[u] if d in B.get(p, ())}


def weak(a, b):
    p, d = a
    q, e = b
    return (p == q and d != e) or (d == e and q in peers[p])


def strong(B, a, b, u):
    p, d = a
    q, e = b
    assert weak(a, b) and d in B[p] and e in B[q]
    if u == "cell":
        assert p == q and B[p] == {d, e}
    else:
        assert d == e and pos(B, u, d) == {p, q}


# Check exact strong links and pairwise incompatibility, including both
# endpoints of each AIC elimination. No reference solution is loaded.
stats = collections.Counter()


def step(B, s):
    k, *a = s
    stats[k] += 1
    if k in ("HS", "NS", "FH"):
        p, d = a[-2:]
        if k != "NS":
            assert pos(B, a[0], d) == {p}
        if k != "HS":
            assert B[p] == {d}
        if k == "FH":
            assert U[a[0]] & B.keys() == {p}
        place(B, p, d)
        return
    if k == "LC":
        u, v, d, L = a
        assert pos(B, u, d) and pos(B, u, d) <= U[v]
        assert set(L) <= U[v] - U[u]
        rem = [(p, d) for p in L]
    elif k in ("NP", "NT", "NQ"):
        u, G, d, L = a
        assert len(set(G)) == len(G) == len(set(d)) == dict(NP=2, NT=3, NQ=4)[k]
        assert set(G) <= U[u] and all(B[p] for p in G)
        assert set.union(*(B[p] for p in G)) == set(map(int, d))
        assert all(p in U[u] - set(G) and set(t) <= set(d) for p, t in L)
        rem = [(p, int(x)) for p, t in L for x in t]
    elif k == "XW":
        d, F, T, L = a
        assert (
            len(set(F)) == len(set(T)) == 2
            and {u[0] for u in F} == {"c"}
            and {u[0] for u in T} == {"r"}
        )
        cover = U[T[0]] | U[T[1]]
        assert all(pos(B, u, d) == U[u] & cover for u in F)
        assert set(L) <= cover - U[F[0]] - U[F[1]]
        rem = [(p, d) for p in L]
    else:
        assert k == "AIC"
        n, reasons, rem = a
        assert len(n) == 2 * len(reasons) >= 4
        for x, y, u in zip(n[::2], n[1::2], reasons):
            strong(B, x, y, u)
        assert all(weak(x, y) for x, y in zip(n[1::2], n[2::2]))
        assert all(weak(t, n[0]) and weak(t, n[-1]) for t in rem)
    for p, d in rem:
        B[p].remove(d)


def run(B, start, end):
    for i in range(start, end + 1):
        try:
            step(B, json.loads(src[i - 1].strip().rstrip(",")))
        except Exception:
            print("failed line", i, src[i - 1])
            raise


expected = iter(
    [
        (57, 216),
        (57, 215),
        (57, 214),
        (57, 213),
        (57, 212),
        (57, 211),
        (56, 204),
        (54, 194),
        (52, 182),
        (50, 165),
        (49, 159),
    ]
)


def state(B):
    counts = len(B), sum(map(len, B.values()))
    assert counts == next(expected)
    print("empty / candidates:", *counts)


assert min(map(len, C.values())) == 3
state(C)
# Opening: prove both exhaustive alternatives impossible on separate copies.
T = cp(C)
place(T, "r9c2", 9)
for s in [
    ("HS", "r6", "r6c7", 9),
    ("HS", "r5", "r5c3", 9),
    ("HS", "c8", "r8c8", 9),
    (
        "NT",
        "r7",
        ["r7c3", "r7c7", "r7c9"],
        "368",
        [("r7c1", "38"), ("r7c4", "368"), ("r7c5", "3"), ("r7c6", "68")],
    ),
]:
    step(T, s)
ring = [
    ("r4c4", 3),
    ("r8c4", 3),
    ("r8c4", 6),
    ("r5c4", 6),
    ("r6c6", 6),
    ("r6c9", 6),
    ("r6c9", 3),
    ("r6c5", 3),
]
for i, u in enumerate(["c4", "c4", "r6", "r6"]):
    strong(T, ring[2 * i], ring[2 * i + 1], u)
    assert weak(ring[2 * i + 1], ring[(2 * i + 2) % 8])
for p in ["r8c4", "r6c9"]:
    T[p] &= {3, 6}
step(T, ("HS", "r6", "r6c1", 8))
assert T["r8c4"] == {3, 6}
for d, i in [(3, 408), (6, 420)]:
    B = cp(T)
    place(B, "r8c4", d)
    run(B, i, i + 3)
    assert pos(B, "r7", 9 - d) == {"r7c7"} and pos(B, "r2", 9 - d) == {"r2c7"}
    run(B, i + 4, i + 4)
    assert not pos(B, "r7", 9 - d)
C["r9c2"].remove(9)
state(C)
# Lines, assumption, contradiction (unit and missing digit or empty cell).
for start, end, p, d, dead, digit in [
    (436, 483, "r6c2", 1, "c8", 3),
    (490, 516, "r9c6", 7, "r7c9", 0),
    (523, 547, "r8c2", 6, "r2", 8),
    (554, 597, "r1c3", 2, "r9c5", 0),
    (604, 650, "r1c3", 1, "r7", 9),
    (657, 696, "r5c3", 9, "r5c8", 0),
    (705, 744, "r4c5", 7, "c6", 5),
    (753, 785, "r4c2", 5, "c8", 8),
    (798, 817, "r3c2", 7, "c4", 8),
]:
    branch.clear()
    B = cp(C)
    place(B, p, d)
    run(B, start, end)
    # Check no placed digit using original units plus all branch placements.
    if digit:
        assert not pos(B, dead, digit)
        assert all(not (q in U[dead] and val == digit) for q, val in assigned + branch)
    else:
        assert B[dead] == set()
    C[p].remove(d)
    if start == 604:
        step(C, ("NS", "r1c3", 3))
    if start == 657:
        step(C, ("HS", "b4", "r6c2", 9))
        step(C, ("NS", "r8c2", 1))
    if start == 705:
        step(C, ("HS", "r4", "r4c7", 7))
        step(C, ("HS", "r5", "r5c6", 7))
    if start == 753:
        step(C, ("NS", "r4c2", 4))
        run(C, 788, 790)
    if start == 798:
        step(C, ("HS", "r3", "r3c1", 7))
    state(C)
before = stats.copy()
run(C, 824, 881)
assert (stats - before)["AIC"] == 6 and sum((stats - before).values()) == 58
assert not C and len(assigned) == 81
A = dict(assigned)
assert all({A[p] for p in s} == D for s in U.values())
print("".join(str(A[p]) for p in sorted(A)), stats)
