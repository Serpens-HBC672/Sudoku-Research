"""Independent, untimed exact-solution check and validation of every JS state."""
import json
from pathlib import Path
base=Path(__file__).parent
baseline=json.loads((base.parent/'results/baseline/js-baseline.json').read_text())
puzzle=baseline['puzzle']
g=list(map(int,puzzle)); row=[0]*9; col=[0]*9; box=[0]*9; sol=[]; nodes=0
def b(i): return i//27*3+(i%9)//3
for i,d in enumerate(g):
    if d:
        m=1<<(d-1)
        assert not ((row[i//9]|col[i%9]|box[b(i)])&m)
        row[i//9]|=m; col[i%9]|=m; box[b(i)]|=m
def dfs():
    global nodes
    if len(sol)>=2:return
    nodes+=1
    i=-1; avail=0; best=10
    for j,d in enumerate(g):
        if d:continue
        m=511&~(row[j//9]|col[j%9]|box[b(j)]); z=m.bit_count()
        if not z:return
        if z<best:i=j;avail=m;best=z
        if best==1:break
    if i<0:sol.append(''.join(map(str,g)));return
    while avail and len(sol)<2:
        m=avail&-avail;avail^=m;g[i]=m.bit_length()
        row[i//9]|=m;col[i%9]|=m;box[b(i)]|=m
        dfs()
        row[i//9]^=m;col[i%9]^=m;box[b(i)]^=m;g[i]=0
dfs()
assert len(sol)==1 and sol[0]==baseline['expected']
print('Unique solution:',sol[0],'MRV nodes',nodes)
g=list(map(int,puzzle)); e=list(map(int,sol[0]))
def peer(i,j):return i!=j and (i//9==j//9 or i%9==j%9 or (i//27==j//27 and i%9//3==j%9//3))
def masks0():
    out=[]
    for i,d in enumerate(g):
        if d:out.append(0);continue
        used=0
        for j,x in enumerate(g):
            if x and peer(i,j):used|=1<<(x-1)
        out.append(511&~used)
    return out
m=masks0(); calls=peak=er=fi=0
records=[json.loads(line) for line in (base/'deferred.jsonl').read_text().splitlines()]
for x in records:
    assert ''.join(map(str,g))==x['beforeGrid'] and m==x['beforeMasks']; f=x['finding']
    if x['kind']=='naked':
        i=9*f['r']+f['c'];d=f['digit']
        # All empty cells were already singles before the filling phase.
        assert all(g[j] or m[j].bit_count()==1 for j in range(81))
        assert not g[i] and m[i]==1<<(d-1) and e[i]==d
        g[i]=d; m=[a&b for a,b in zip(m,masks0())];fi+=1
    else:
        assert fi==0 and f['technique']=='dynamicNishioChain' and len(f['eliminations'])==1
        for y in f['eliminations']:
            i=9*y['r']+y['c']; d=y['digit'];bit=1<<(d-1)
            assert not g[i] and m[i]&bit and e[i]!=d;m[i]&=~bit
        calls+=x['calls'];peak=max(peak,x['calls']);er+=1
    assert ''.join(map(str,g))==x['afterGrid'] and m==x['afterMasks']
    assert all(g[i]==e[i] if g[i] else m[i]&(1<<(e[i]-1)) for i in range(81))
assert g==e and not any(m) and (er,fi,calls,peak)==(197,60,45312,6783)
print('Independent reference verification passed',len(records),'states.')
