"""Verify a complete trace or explicitly seeded suffix against the canonical TSV."""
import argparse,hashlib
from pathlib import Path
base=Path(__file__).parent.parent
reference=[x.split('\t') for x in (base/'canonical.tsv').read_text().splitlines()]
p=argparse.ArgumentParser()
p.add_argument('paths',nargs='+')
p.add_argument('--offset',type=int,default=0,help='zero for full-board prefix; 193 for the separately seeded Bash diagnostic')
a=p.parse_args()
for name in a.paths:
    rows=[]
    for s in Path(name).read_text().splitlines():
        t=s.split('\t')
        if len(t)!=7 or not t[0].isdigit():continue
        n,k,i,d,c,g,m=t
        k={'dynamic':'E','naked':'F','E':'E','F':'F','eliminate':'E','fill':'F'}[k]
        rows.append([n,k,i,d,c,g,m])
    assert len(rows)<=len(reference)-a.offset
    for n,(x,y) in enumerate(zip(rows,reference[a.offset:])):
        assert x==y,(name,n+a.offset+1,x[:5],y[:5])
    normalized=''.join('\t'.join(x)+'\n' for x in rows)
    print(name,len(rows),'of',len(reference)-a.offset,'verified; calls=',sum(int(x[4]) for x in rows),'sha256=',hashlib.sha256(normalized.encode()).hexdigest())
