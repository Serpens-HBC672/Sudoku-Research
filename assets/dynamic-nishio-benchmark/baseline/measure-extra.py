"""One-worker sequential extension; no reruns of earlier languages."""
import json,os,subprocess,re,time
from pathlib import Path
base=Path(__file__).resolve().parent
out=base/'measurements-extra';out.mkdir(exist_ok=True)
expected=(base.parent/'verification/canonical.tsv').read_text().splitlines()
# Three fresh processes for the fast compiler run; single fresh sample for the
# slower interpreters to keep the extension bounded. No cross-tool timing ranks
# asserted from the preliminary parallel diagnostics.
tests=[('Swift',1),('LuaJIT',1),('PHP',1),('Swift',2),('Ruby',1),('Lua',1),('Swift',3)]
rows=[]
for name,run in tests:
 key=name.lower();p=out/f'{key}-{run}.tsv';cmd=None
 env=dict(os.environ);env.update(LC_ALL='C')
 if name=='Swift':
  cwd=base/'ports/swift';cmd=['./nishio-swift']
 elif name=='Lua':
  cwd=base/'ports/lua';cmd=['lua','bench.lua',str(p)]
 elif name=='LuaJIT':
  cwd=base/'ports/lua';cmd=['luajit','bench_luajit.lua',str(p)]
 elif name=='PHP':
  cwd=base/'ports/php';cmd=['php','-d','opcache.enable_cli=0','nishio.php','--trace',str(p)]
 else:
  cwd=base/'ports/ruby';cmd=['ruby','--disable-gems','nishio.rb',str(p)]
 t=time.monotonic();rec=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True,check=True,timeout=300);wall=time.monotonic()-t
 if name=='Swift':p.write_text(rec.stdout)
 actual=[]
 for line in p.read_text().splitlines():
  a=line.split('\t');a[1]={'E':'E','F':'F','dynamic':'E','naked':'F'}[a[1]];actual.append('\t'.join(a))
 assert actual==expected,(name,run,len(actual))
 if name=='Swift':sec=float(re.search(r'seconds=([0-9.]+)',rec.stderr)[1])
 elif name in ['Lua','LuaJIT']:sec=json.loads(rec.stdout)['cpu_seconds']
 elif name=='PHP':sec=json.loads(rec.stdout)['seconds']
 else:sec=float(re.search(r'elapsed_s=([0-9.]+)',rec.stdout)[1])
 row=dict(language=name,run=run,internalSeconds=sec,externalSeconds=wall,internalClock='process CPU' if name in ['Lua','LuaJIT'] else 'monotonic wall',traceMatch=True,output=rec.stderr if name=='Swift' else rec.stdout)
 rows.append(row);(out/'timings.json').write_text(json.dumps(rows,indent=2)+'\n');print(name,run,sec,wall,'exact',flush=True)
