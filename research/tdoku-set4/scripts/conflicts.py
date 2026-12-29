"""Check every reported contradiction against fresh exact-cover solutions on stdin."""
import csv
import re
import sys
from collections import Counter

solutions = {}
for i,n,solution in map(str.split,sys.stdin):
    assert n=='1' and len(solution)==81 and i not in solutions
    solutions[i] = solution
seen = set()
actions = Counter()
with open('data/rejected.csv') as f:
    for r in csv.DictReader(f):
        i = r['id']
        assert i not in seen
        seen.add(i)
        answer = solutions[i]
        assert len(r['before'])==243
        state = [int(r['before'][j:j+3],16) for j in range(0,243,3)]
        for v,d in zip(state,map(int,answer)):
            assert v==512+d if v>511 else v & (1<<(d-1))
        bad = r['conflicts'].split()
        assert bad and len(set(bad))==len(bad)
        for label in bad:
            row,col,digit = map(int,re.fullmatch(r'r([1-9])c([1-9])=([1-9])',label).groups())
            cell = (row-1)*9+col-1
            assert state[cell]<=511 and int(answer[cell])==digit
            actions[r['technique']] += 1
assert seen==solutions.keys() and len(seen)==832 and sum(actions.values())==1599
print(len(seen),sum(actions.values()),actions)
