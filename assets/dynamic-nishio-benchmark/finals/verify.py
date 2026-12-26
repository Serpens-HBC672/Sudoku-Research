"""Verify canonical rows, independently of timing and solver implementation."""
import argparse,hashlib
from pathlib import Path
base=Path(__file__).parent
ref=(base.parent/'canonical.tsv').read_text()
a=argparse.ArgumentParser();a.add_argument('traces',nargs='+')
for name in a.parse_args().traces:
 rows=[]
 for line in Path(name).read_text().splitlines():
  x=line.split('\t')
  if len(x)==7 and x[0].isdigit():
   x[1]={'E':'E','F':'F','dynamic':'E','naked':'F','eliminate':'E','fill':'F'}[x[1]];rows.append('\t'.join(x))
 data=''.join(x+'\n' for x in rows)
 assert data==ref,(name,len(rows),next((i+1 for i,(a,b) in enumerate(zip(data.splitlines(),ref.splitlines())) if a!=b),None))
 print(name,len(rows),'exact',hashlib.sha256(data.encode()).hexdigest())
