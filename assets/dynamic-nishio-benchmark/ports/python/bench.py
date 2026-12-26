#!/usr/bin/env python3
"""Port of archived Dynamic Nishio, strict deferred fills. No other techniques."""
import argparse
import json
import time
from pathlib import Path

ROW = [i // 9 for i in range(81)]
COL = [i % 9 for i in range(81)]
BOX = [r // 3 * 3 + c // 3 for r,c in zip(ROW,COL)]
POS = [r % 3 * 3 + c % 3 for r,c in zip(ROW,COL)]
UNITS = [[i for i in range(81) if kind[i] == j] for kind in (ROW,COL,BOX) for j in range(9)]
UNIT_IDS = [(r,9+c,18+b) for r,c,b in zip(ROW,COL,BOX)]
UNIT_BITS = [(1<<c,1<<r,1<<p) for r,c,p in zip(ROW,COL,POS)]
# JS PEERS_TABLE order is row, column, then box, preserving insertion.
PEERS = [list(dict.fromkeys(j for u in UNIT_IDS[i] for j in UNITS[u] if j != i)) for i in range(81)]
DIGITS = range(1,10)
BITS = [0]+[1<<(d-1) for d in DIGITS]
ALL = 511
BUDGET = 6790
PUZZLE = "000000012000000003002300400001800005060070800000009000008500000900040500470006000"

def digits(mask):
    return [d for d in DIGITS if mask & BITS[d]]

def combinations(a,k):
    out=[]
    def visit(start,chosen):
        if len(chosen)==k:
            out.append(chosen.copy());return
        for i in range(start,len(a)):
            chosen.append(a[i]);visit(i+1,chosen);chosen.pop()
    visit(0,[])
    return out

def naked(g,m):
    for i in range(81):
        if not g[i] and m[i] and not m[i] & (m[i]-1):
            return True, [(i,m[i].bit_length())]

def hidden(g,m):
    for cells in UNITS:
        present={g[i] for i in cells if g[i]}
        for d in DIGITS:
            if d in present: continue
            bit=BITS[d]; spot=-1; n=0
            for i in cells:
                if not g[i] and m[i]&bit:
                    n+=1
                    if n>1: break
                    spot=i
            if n==1: return True,[(spot,d)]

def locked(g,m):
    for b in range(9):
        cells=UNITS[18+b]
        for d in DIGITS:
            bit=BITS[d]; spots=[i for i in cells if not g[i] and m[i]&bit]
            if len(spots)<2:continue
            rows={ROW[i] for i in spots}; cols={COL[i] for i in spots}
            if len(rows)==1:
                r=next(iter(rows));e=[(i,d) for i in UNITS[r] if BOX[i]!=b and not g[i] and m[i]&bit]
                if e:return False,e
            if len(cols)==1:
                c=next(iter(cols));e=[(i,d) for i in UNITS[9+c] if BOX[i]!=b and not g[i] and m[i]&bit]
                if e:return False,e
    for offset,axis in ((0,ROW),(9,COL)):
        for j in range(9):
            cells=UNITS[offset+j]
            for d in DIGITS:
                bit=BITS[d];spots=[i for i in cells if not g[i] and m[i]&bit]
                if len(spots)<2:continue
                boxes={BOX[i] for i in spots}
                if len(boxes)==1:
                    b=next(iter(boxes));e=[(i,d) for i in UNITS[18+b] if axis[i]!=j and not g[i] and m[i]&bit]
                    if e:return False,e

def naked_subset(g,m,k):
    for cells in UNITS:
        eligible=[i for i in cells if not g[i] and 2<=m[i].bit_count()<=k]
        if len(eligible)<k:continue
        for combo in combinations(eligible,k):
            mask=0
            for i in combo: mask|=m[i]
            if mask.bit_count()!=k:continue
            cs=set(combo);e=[]
            for i in cells:
                if i not in cs and not g[i]:
                    e.extend((i,d) for d in digits(m[i]&mask))
            if e:return False,e

def hidden_subset(g,m,k):
    for cells in UNITS:
        present={g[i] for i in cells if g[i]}
        pos={d:[i for i in cells if not g[i] and m[i]&BITS[d]] for d in DIGITS if d not in present}
        eligible=[d for d,p in pos.items() if 2<=len(p)<=k]
        if len(eligible)<k:continue
        for dc in combinations(eligible,k):
            cs=dict.fromkeys(i for d in dc for i in pos[d]) # insertion order
            if len(cs)!=k:continue
            mask=0
            for d in dc:mask|=BITS[d]
            e=[(i,d) for i in cs for d in digits(m[i]&~mask)]
            if e:return False,e

def fish(g,m,k):
    for d in DIGITS:
        bit=BITS[d]
        for bo,co,ba,ca in ((0,9,ROW,COL),(9,0,COL,ROW)):
            units=[]
            for j in range(9):
                p=[i for i in UNITS[bo+j] if not g[i] and m[i]&bit]
                if 2<=len(p)<=k:units.append((j,p))
            if len(units)<k:continue
            for combo in combinations(units,k):
                covers=dict.fromkeys(ca[i] for _,ps in combo for i in ps)
                if len(covers)!=k:continue
                bases={j for j,_ in combo}
                e=[(i,d) for j in covers for i in UNITS[co+j] if ba[i] not in bases and not g[i] and m[i]&bit]
                if e:return False,e

def propagate(grid,base,i0,d0,dynamic,budget):
    budget[0]+=1
    if budget[0]>BUDGET:return False
    g=grid.copy()
    true={i0*9+d0-1}; false=set()
    g[i0]=d0
    m=[0]*81; ud=[[0]*10 for _ in range(27)]; placed=[0]*27
    for i,v in enumerate(g):
        if v:
            for u in UNIT_IDS[i]:placed[u]|=BITS[v]
    for i,v in enumerate(g):
        if not v:
            # Source uses a full raw-candidate row/column/box scan, despite
            # having the placedMask table. Preserve its operation pattern.
            r,c,b=ROW[i],COL[i],BOX[i]
            used=0
            for j in range(9):
                if g[r*9+j]:used|=BITS[g[r*9+j]]
                if g[j*9+c]:used|=BITS[g[j*9+c]]
            for j in UNITS[18+b]:
                if g[j]:used|=BITS[g[j]]
            m[i]=ALL&~used&base[i]
    for i,mask in enumerate(m):
        for d in digits(mask):
            for u,p in zip(UNIT_IDS[i],UNIT_BITS[i]):ud[u][d]|=p
    touched=set(range(81)); tr=set(range(243))
    def clear_positions(i,d):
        for u,p in zip(UNIT_IDS[i],UNIT_BITS[i]):
            if ud[u][d]&p:
                ud[u][d]&=~p;tr.add((d-1)*27+u)
    def clear_candidate(i,d):
        if m[i]&BITS[d]:
            m[i]&=~BITS[d];touched.add(i);clear_positions(i,d)
    def mark_true(i,d):
        f=i*9+d-1
        if f in true:return True
        if f in false:return False
        if g[i]:return g[i]==d
        if not m[i]&BITS[d]:return False
        true.add(f)
        for dd in digits(m[i]):clear_positions(i,dd)
        m[i]=0;g[i]=d
        for u in UNIT_IDS[i]:placed[u]|=BITS[d]
        for j in PEERS[i]:
            if not g[j]:clear_candidate(j,d)
        return True
    def mark_false(i,d):
        f=i*9+d-1
        if f in false:return True
        if f in true:return False
        if g[i]:return True
        false.add(f);clear_candidate(i,d);return True
    def nested():
        if budget[0]>BUDGET:return
        cand=[(i,d,m[i].bit_count()) for i in range(81) if not g[i] for d in digits(m[i])]
        cand.sort(key=lambda t:t[2])
        for i,d,_ in cand:
            if budget[0]>BUDGET:return
            if propagate(g,m,i,d,False,budget):return False,[(i,d)]
    for _ in range(200):
        f=naked(g,m) or hidden(g,m) or locked(g,m)
        if not f and dynamic:
            f=(naked_subset(g,m,2) or hidden_subset(g,m,2) or naked_subset(g,m,3)
               or hidden_subset(g,m,3) or fish(g,m,2) or fish(g,m,3) or nested())
        if not f:break
        fill,actions=f
        for i,d in actions:
            if not (mark_true(i,d) if fill else mark_false(i,d)):return True
        for i in sorted(touched):
            if not g[i] and not m[i]:return True
        for k in sorted(tr):
            d,u=divmod(k,27);d+=1
            if not ud[u][d] and not placed[u]&BITS[d]:return True
        touched.clear();tr.clear()
    return False

def dynamic_nishio(g,m):
    budget=[0]
    for i in range(81):
        if g[i]:continue
        for d in digits(m[i]):
            if propagate(g,m,i,d,True,budget):return i,d,budget[0]
    return -1,-1,budget[0]

def initial_masks(g):
    m=[]
    for i,v in enumerate(g):
        used=0
        for j in PEERS[i]:
            used|=BITS[g[j]]
        m.append(0 if v else ALL&~used)
    return m

def benchmark(trace=False):
    g=list(map(int,PUZZLE));m=initial_masks(g)
    steps=[];calls=peak=deletions=fills=0
    t=time.perf_counter()
    while any(v.bit_count()>1 for v in m):
        i,d,c=dynamic_nishio(g,m);calls+=c;peak=max(peak,c)
        if i<0:raise RuntimeError('stalled')
        m[i]&=~BITS[d];deletions+=1
        steps.append((deletions,'dynamic',i,d,c,g.copy(),m.copy()))
        if trace and deletions<=12:
            print(f'progress {deletions}, {i}, {d}, {c}, {time.perf_counter()-t:.3f}s',flush=True)
    while 0 in g:
        f=naked(g,m)
        if not f:raise RuntimeError('naked single stalled')
        i,d=f[1][0];g[i]=d;m[i]=0
        for j in PEERS[i]:
            if not g[j]:m[j]&=~BITS[d]
        fills+=1;steps.append((deletions+fills,'naked',i,d,0,g.copy(),m.copy()))
    elapsed=time.perf_counter()-t
    print(json.dumps(dict(seconds=elapsed,dynamic=deletions,naked=fills,calls=calls,peak=peak,grid=''.join(map(str,g)))))
    return steps

def verify(steps,ref):
    records=[json.loads(line) for line in Path(ref).read_text().splitlines()]
    assert len(steps)==len(records)
    for (n,k,i,d,c,g,m),r in zip(steps,records):
        f=r["finding"]
        a=f["eliminations"][0] if k=="dynamic" else f
        expected=(r["step"],r["kind"],a["r"]*9+a["c"],a["digit"],r["calls"],r["afterGrid"],r["afterMasks"])
        actual=(n,k,i,d,c,''.join(map(str,g)),m)
        if actual!=expected:raise AssertionError(f'mismatch {n}: {actual[:5]} vs {expected[:5]}')
    print(f'EXACT TRACE PASS: {len(steps)} steps')
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument('--verify');p.add_argument('--trace');p.add_argument('--progress',action='store_true')
    a=p.parse_args()
    steps=benchmark(a.progress)
    if a.verify:verify(steps,a.verify)
    if a.trace:
        with open(a.trace,'w') as f:
            for n,k,i,d,c,g,m in steps:
                print(n,k,i,d,c,''.join(map(str,g)),','.join(map(str,m)),sep='\t',file=f)
