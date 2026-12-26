import json,sys,hashlib
from pathlib import Path
base=Path(__file__).parent
records=[json.loads(line) for line in (base/'deferred.jsonl').read_text().splitlines()]
expected=[]
for r in records:
 f=r['finding']; k='E' if r['kind']=='dynamic' else 'F'; a=f['eliminations'][0] if k=='E' else f
 expected.append((r['step'],k,a['r']*9+a['c'],a['digit'],r['calls'],r['afterGrid'],','.join(map(str,r['afterMasks']))))
assert len(expected)==257
canonical=''.join('\t'.join(map(str,x))+'\n' for x in expected)
assert (base/'canonical.tsv').read_text() == canonical, 'stored reference mismatch'
print('canonical_sha256',hashlib.sha256(canonical.encode()).hexdigest())
for name in sys.argv[1:]:
 rows=[] 
 for line in Path(name).read_text().splitlines():
  t=line.split('\t')
  if t[0]=='result':continue
  if len(t)==9: # C/C++ includes before state and uses calls first
   n,k,c,i,d,bg,bm,g,m=t
   rec=records[int(n)-1]; assert bg==rec['beforeGrid'];assert bm==','.join(map(str,rec['beforeMasks']))
  else:
   n,k,i,d,c,g,m=t
  rows.append((int(n),{'E':'E','F':'F','dynamic':'E','naked':'F'}[k],int(i),int(d),int(c),g,m))
 assert rows==expected,(name, len(rows),next((i for i,(a,b) in enumerate(zip(rows,expected)) if a!=b),None))
 print(name,'257/257 EXACT')
