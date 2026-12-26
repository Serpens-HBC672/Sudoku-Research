"""Fresh-process sequential timings of checked pure JS optimization variants."""
import json, random, statistics, subprocess, time
from pathlib import Path
base=Path(__file__).resolve().parent
outdir=base/'measurements';outdir.mkdir(exist_ok=True)
variants=['optimized','optimized-indexed','optimized-packed','optimized-lookups','optimized-final','optimized-transition']
rng=random.Random(6790)
results=[]
for round in range(1,8):
    order=variants.copy();rng.shuffle(order)
    for name in order:
        start=time.monotonic()
        out=subprocess.run(['node',f'{name}.mjs','1'],cwd=base,capture_output=True,text=True,check=True)
        elapsed=time.monotonic()-start
        row=json.loads(out.stdout)
        assert row['traceMatch'] and (row['elim'],row['fill'],row['counts'],row['peak'])==(197,60,45312,6783)
        row.update(variant=name,round=round,externalSeconds=elapsed)
        results.append(row)
        print(round,name,f"{row['seconds']*1000:.3f} ms",flush=True)
        (outdir/'optimized-timings.json').write_text(json.dumps(results,indent=2)+'\n')
for name in variants:
    v=[x['seconds'] for x in results if x['variant']==name]
    print(name,'median',statistics.median(v),'min',min(v),'max',max(v))
