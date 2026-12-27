"""Print one joined case as standalone JSON for a bug report or local replay."""
import gzip
import json
import sys
from audit import DATA, dataset, table

i = int(sys.argv[1])
records = table('studio')
if i not in records:
    raise SystemExit('Choose a set 5 ID from data/comparison.csv')
rust = next(t for t in map(json.loads,gzip.open(DATA/'rust5.jsonl.gz')) if t['id']==i)
result = dict(id=i, puzzle=dataset(5)[i], studio=records[i], rust=rust)
for profile in ['default', 'expanded']:
    result['hodoku_'+profile] = table('hodoku-'+profile)[i]
for t in map(json.loads,(DATA/'rejections.jsonl').read_text().splitlines()):
    if int(t['id']) == i:
        result['rejection'] = t
print(json.dumps(result, indent=2))
