"""Describe candidate structure for initial stalls. Provide id/grid pairs on stdin."""
import csv
import statistics
import sys
from collections import Counter

peers = []
for i in range(81):
    r,c = divmod(i,9)
    peers.append({j for j in range(81) if j//9==r or j%9==c or
                  (j//27,j%9//3)==(r//3,c//3)})
grids = {int(i):p for i,p in map(str.split,sys.stdin)}
with open('data/paired.csv') as f:
    rows = list(csv.DictReader(f))
assert grids.keys()=={int(t['id']) for t in rows}


def shared(t):
    return t['ss_status']=='giveup' and t['rust_steps']==t['hd_steps']==t['ss_steps']=='0'


def feature(t):
    p = grids[int(t['id'])]
    sizes = [len(set('123456789')-{p[j] for j in peers[i]}) for i,c in enumerate(p) if c=='0']
    assert min(sizes)>1
    return (81-len(sizes),sum(sizes),sizes.count(2),sizes.count(3))


for label,group in [('shared',[t for t in rows if shared(t)]),
                    ('supplement shared',[t for t in rows if t['zero_sample']=='1' and shared(t)]),
                    ('supplement SS solved',[t for t in rows if t['zero_sample']=='1' and t['ss_status']=='solved'])]:
    values = [feature(t) for t in group]
    print(label,len(values),'no bivalue',sum(v[2]==0 for v in values))
    for k,col in zip(['givens','candidates','bivalue','trivalue'],zip(*values)):
        print(k,min(col),statistics.median(col),max(col))
    if label=='shared':
        print('Reveal distribution',Counter(t['reveals'] for t in group))
        for k in sorted(set(t['reveals'] for t in group)):
            t = next(t for t in group if t['reveals']==k)
            print('First ID',k,t['id'],feature(t))
    if label.endswith('solved'):
        print('First labels',Counter(t['ss_first'] for t in group))
        print('Exocet openings', sum('Exocet' in t['ss_first'] for t in group))
