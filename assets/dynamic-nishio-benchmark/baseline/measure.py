import os,sys,subprocess,json,time,re,random,statistics
from pathlib import Path
base=Path(__file__).resolve().parent
out=base/'measurements';out.mkdir(exist_ok=True)
canon=(base.parent/'verification/canonical.tsv').read_text()
expected=[tuple(x.split('\t')) for x in canon.splitlines()]
solution=expected[-1][5]
names=['WASM','Rust','C','C++','C#','Java','Kotlin','Go','Python']
rng=random.Random(6790)
results=[]
for round in range(1,4):
 order=names.copy();rng.shuffle(order)
 for name in order:
  key=name.replace('+','p').replace('#','sharp')
  path=out/f'{round}-{key}.tsv';stdout=out/f'{round}-{key}.stdout';stderr=out/f'{round}-{key}.stderr'
  env=dict(os.environ);env.update(LC_ALL='C',GOMAXPROCS='1',DOTNET_PROCESSOR_COUNT='1')
  cwd=base
  if name=='WASM':cmd=['node','ports/wasm/bench.mjs']
  elif name=='Rust':cmd=['ports/rust/nishio-rust']
  elif name=='C':cmd=['ports/c/nishio','--trace']
  elif name=='C++':cmd=['ports/cpp/nishio','--trace']
  elif name=='C#':
   cwd=base/'ports/csharp';cmd=['dotnet','bin/Release/net11.0/Benchmark.dll',str(path)]
  elif name=='Java':cwd=base/'ports/java';cmd=['java','-XX:ActiveProcessorCount=1','-Xms128m','-Xmx1g','Nishio',str(path)]
  elif name=='Kotlin':cwd=base/'ports/kotlin';cmd=['java','-XX:ActiveProcessorCount=1','-Xms128m','-Xmx1g','-jar','nishio.jar',str(path)]
  elif name=='Go':cmd=['ports/go/nishio-go','-trace',str(path)]
  else:cmd=['python3','ports/python/bench.py','--verify','../verification/deferred.jsonl','--trace',str(path)]
  t=time.monotonic();p=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True,check=True,timeout=300);external=time.monotonic()-t
  stdout.write_text(p.stdout);stderr.write_text(p.stderr)
  if name in ['WASM','Rust','C','C++']:path.write_text(p.stdout)
  rows=[]
  for line in path.read_text().splitlines():
   a=line.split('\t')
   if a[0]=='result':continue
   if len(a)==9:
    n,k,c,i,d,bg,bm,g,m=a
   else:n,k,i,d,c,g,m=a
   rows.append((n,{'dynamic':'E','naked':'F','E':'E','F':'F'}[k],i,d,c,g,m))
  assert rows==expected,(name,round,len(rows))
  if name=='WASM': sec=json.loads(p.stderr)['seconds']
  elif name=='Rust':sec=float(re.search(r'seconds=([0-9.]+)',p.stderr)[1])
  elif name in ['C','C++']:sec=float(p.stdout.splitlines()[0].split('\t')[2])/1000
  elif name=='C#':sec=float(re.search(r'elapsed_ms=([0-9.]+)',p.stdout)[1])/1000
  elif name in ['Java','Kotlin']:sec=float(re.search(r'elapsed_s=([0-9.]+)',p.stdout)[1])
  elif name=='Go':sec=json.loads(p.stdout)['ElapsedMs']/1000
  else:sec=json.loads(p.stdout.splitlines()[0])['seconds']
  rec=dict(round=round,language=name,seconds=sec,externalSeconds=external,traceMatch=True,command=cmd,cwd=str(cwd.relative_to(base)),output=(p.stderr if name in ['Rust','WASM'] else p.stdout.splitlines()[0]))
  results.append(rec);(out/'timings.json').write_text(json.dumps(results,indent=2));print(f'{round} {name:7s} {sec:10.6f} seconds (wall including process {external:.4f}) exact',flush=True)
print('COMPLETE')
for n in names:
 v=[r['seconds'] for r in results if r['language']==n];print(n,v,'median',statistics.median(v),flush=True)
