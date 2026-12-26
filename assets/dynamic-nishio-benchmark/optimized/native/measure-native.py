#!/usr/bin/env python3
"""Native finals: pinned, randomized sequential fresh and repeated-process runs."""
import argparse,hashlib,json,random,re,statistics,subprocess,time
from pathlib import Path
base=Path(__file__).parent.resolve()
parser=argparse.ArgumentParser()
parser.add_argument('--cpu',type=int,default=3)
parser.add_argument('--fresh-rounds',type=int,default=21)
parser.add_argument('--warm-blocks',type=int,default=3)
parser.add_argument('--warm-solves',type=int,default=31)
parser.add_argument('--entrants',nargs='+',default=['C','C++','Rust','ASM'])
args=parser.parse_args()
out=base/'measurements';out.mkdir(exist_ok=True)
reference=(base.parents[1]/'verification/canonical.tsv').read_text();ref_hash=hashlib.sha256(reference.encode()).hexdigest()
answer=reference.splitlines()[-1].split('\t')[5]
rng=random.Random(6790);results=[]
def run(name,count,tag):
 key=name.replace('+','p')
 trace=out/f'{tag}-{key}.tsv';cmd=None
 if name=='C':
  cmd=['ports/c/nishio',str(count),'--trace']
 elif name=='C++':
  cmd=['ports/cpp/nishio-cpp','--repeat',str(count),'--trace',str(trace)]
 elif name=='Rust':
  cmd=['ports/rust/nishio-rust',str(count)]
 elif name=='ASM':
  cmd=['ports/asm/nishio-asm',str(count),'--trace']
 else:raise ValueError(name)
 cmd=['taskset','-c',str(args.cpu),*cmd]
 start=time.monotonic();p=subprocess.run(cmd,cwd=base,capture_output=True,text=True,check=True,timeout=60);wall=time.monotonic()-start
 (out/f'{tag}-{key}.stdout').write_text(p.stdout);(out/f'{tag}-{key}.stderr').write_text(p.stderr)
 times=[]
 if name=='C':
  for l in p.stderr.splitlines():
   t=l.split('\t');assert list(map(int,t[1:]))==[197,60,45312,6783,257];times.append(float(t[0]))
  trace.write_text(p.stdout)
 elif name=='C++':
  for l in p.stdout.splitlines():
   r=json.loads(l);assert (r['elim'],r['fill'],r['counts'],r['peak'],r['steps'])==(197,60,45312,6783,257);times.append(r['seconds'])
 elif name=='Rust':
  for l in p.stderr.splitlines():
   m=re.search(r'seconds=([0-9.]+)(?: run=\d+)? eliminations=(\d+) fills=(\d+) calls=(\d+) peak=(\d+) final=(\d+)',l)
   assert m and list(map(int,m.groups()[1:5]))==[197,60,45312,6783] and m[6]==answer,l
   times.append(float(m[1]))
  trace.write_text(p.stdout)
 else:
  ts=[]
  for l in p.stdout.splitlines():
   if l.startswith('result\t'):
    x=l.split('\t');assert x[1]=='solved' and list(map(int,x[3:8]))==[197,60,45312,6783,257] and x[8]==answer
    times.append(float(x[2])/1000)
   else:ts.append(l)
  trace.write_text('\n'.join(ts)+'\n')
 assert len(times)==count,(name,len(times),count)
 assert trace.read_text()==reference,(name,tag,'trace mismatch')
 return dict(entrant=name,tag=tag,seconds=times,wallProcessSeconds=wall,traceSHA256=ref_hash,traceMatch=True,callsEach=45312,peakEach=6783,stepsEach=257)
for r in range(1,args.fresh_rounds+1):
 order=args.entrants.copy();rng.shuffle(order)
 for name in order:
  x=run(name,1,'fresh-'+str(r));x['phase']='fresh';x['round']=r;results.append(x)
  print(x['tag'],name,f"{x['seconds'][0]*1000:.3f} ms",flush=True)
  (out/'native-timings.json').write_text(json.dumps(results,indent=2)+'\n')
for r in range(1,args.warm_blocks+1):
 order=args.entrants.copy();rng.shuffle(order)
 for name in order:
  x=run(name,args.warm_solves,'warm-'+str(r));x['phase']='warm';x['round']=r;x['warmupDiscarded']=1;results.append(x)
  print(x['tag'],name,f"{statistics.median(x['seconds'][1:])*1000:.3f} ms median",flush=True)
  (out/'native-timings.json').write_text(json.dumps(results,indent=2)+'\n')
for name in args.entrants:
 cold=[x['seconds'][0] for x in results if x['entrant']==name and x['phase']=='fresh']
 warm=[v for x in results if x['entrant']==name and x['phase']=='warm' for v in x['seconds'][1:]]
 print(name,'cold median',statistics.median(cold),'range',min(cold),max(cold),'warm median',statistics.median(warm),'range',min(warm),max(warm),flush=True)
