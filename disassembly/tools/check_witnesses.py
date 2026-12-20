"""Independent 9×9 MRV solver. Validate fixture actions without consulting WASM."""
import json
import sys
from pathlib import Path

def solve(g, cap=2):
    g=list(map(int,g)); rs=[0]*9; cs=[0]*9; bs=[0]*9
    def ids(i):return i//9,i%9,i//27*3+i%9//3
    for i,d in enumerate(g):
        if not d:continue
        r,c,b=ids(i);bit=1<<(d-1)
        if (rs[r]|cs[c]|bs[b])&bit:return []
        rs[r]|=bit;cs[c]|=bit;bs[b]|=bit
    out=[]
    def visit():
        pick=-1;best=10
        for i,d in enumerate(g):
            if not d:
                r,c,b=ids(i);opts=511&~(rs[r]|cs[c]|bs[b]);n=opts.bit_count()
                if n==0:return
                if n<best:
                    pick=i;best=n;mask=opts
                    if n==1:break
        if pick<0:
            out.append(''.join(map(str,g)));return
        r,c,b=ids(pick)
        while mask and len(out)<cap:
            bit=mask&-mask;mask-=bit;g[pick]=bit.bit_length()
            rs[r]^=bit;cs[c]^=bit;bs[b]^=bit
            visit()
            rs[r]^=bit;cs[c]^=bit;bs[b]^=bit
        g[pick]=0
    visit()
    return out

def check(g, grid, masks, alternatives):
    answers=solve(g)
    assert len(answers)==1
    a=answers[0]
    assert all(g[i]=='0' or g[i]==grid[i] for i in range(81))
    for i,x in enumerate(grid):
        assert (x==a[i] and masks[i]==0) if x!='0' else masks[i] & (1<<(int(a[i])-1))
        if x=='0':
            for j,y in enumerate(grid):
                if y=='0' or not (j//9==i//9 or j%9==i%9 or (j//27,j%9//3)==(i//27,i%9//3)):continue
                assert not masks[i]&(1<<(int(y)-1)),(i,j,y)
    for actions in alternatives:
        ms=masks.copy()
        for i,d in actions:
            assert grid[i]=='0' and ms[i] & (1<<(d-1))
            assert not solve(g[:i]+str(d)+g[i+1:],cap=1),(i,d)
            ms[i] &= ~(1<<(d-1))
            assert ms[i] != 0
    return a

def run(root):
    for f in sorted((root/'fixtures').glob('*.json')):
        a=json.loads(f.read_text())
        b=json.loads((root/'evidence'/'positives'/(f.stem+'.json')).read_text())
        acts=lambda s: [(e['index'],d) for e in s['eliminations'] for d in e['candidates']]
        assert any(set(map(tuple,a['expect']))<=set(acts(s)) for s in b['steps'])
        truth=check(a['givens'],a['grid'],a['masks'],[acts(s) for s in b['steps']])
        print(f.name, len(b['steps']), sum(len(acts(s)) for s in b['steps']), truth)

if __name__=='__main__':
    run(Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).resolve().parents[1]))
