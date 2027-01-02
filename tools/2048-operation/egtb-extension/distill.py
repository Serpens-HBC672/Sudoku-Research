#!/usr/bin/env python3
"""Distil real official L3f-256 classic uint32 .book layers to an exact-key overlay.
A 6-byte key/rate per record; 32 MiB combined uncompressed data budget.
No synthetic success rates or padding. Old hash hits are excluded.
"""
import argparse, pathlib, re, json, struct, hashlib, gzip
import numpy as np
P=argparse.ArgumentParser()
P.add_argument('tables',type=pathlib.Path)
P.add_argument('old_cpp',type=pathlib.Path)
P.add_argument('out',type=pathlib.Path)
P.add_argument('--budget-mib',type=int,default=32)
P.add_argument('--min-rate',type=float,default=.75)
P.add_argument('--pilot-rows',type=int,default=0)
a=P.parse_args()
a.out.mkdir(parents=True,exist_ok=True)
OLD_BYTES=2806535
MAGIC=b'EGTBX256'
HEADER_BYTES=16
CAP=(a.budget_mib*2**20-OLD_BYTES-HEADER_BYTES)//6
if a.pilot_rows: CAP=min(CAP,a.pilot_rows)
assert CAP>0
MASK=np.uint64(0xfff0fff)
OFFSETS=[12,28,32,36,40,44,48,52,56,60]
POWERS=[9**i for i in range(10)]
SCALE=4000000000
DT=np.dtype([('board','<u8'),('success','<u4')],align=False)
assert DT.itemsize==12
source=a.old_cpp.read_text()
def arr(name,dtype):
 m=re.search(r'\b'+name+r'\[\d*\]\s*=\s*\{([^}]+)\}',source)
 if not m:raise RuntimeError('missing '+name)
 return np.fromiter((int(x,0) for x in re.findall(r'0x[\da-fA-F]+|\d+',m.group(1))),dtype=dtype)
B=arr('EGTB256_B',np.uint32);L=arr('EGTB256_L',np.uint32)
old={}
for i,(b,l) in enumerate(zip(B,L)):
 if b and l:old[i]=(arr(f'layer_{i}_seeds',np.uint16),arr(f'layer_{i}_sigs',np.uint8),arr(f'layer_{i}_rates',np.uint16))
def mix(k):
 k=k.copy().astype(np.uint32)
 k^=k>>np.uint32(16);k*=np.uint32(0x85ebca77);k^=k>>np.uint32(13);k*=np.uint32(0xc2b2ae3d);k^=k>>np.uint32(16)
 return k
def encode(boards):
 k=np.zeros(len(boards),dtype=np.uint32);ok=(boards&MASK)==MASK;mass=np.zeros(len(boards),dtype=np.uint16)
 for off,pow9 in zip(OFFSETS,POWERS):
  rank=((boards>>np.uint64(off))&15).astype(np.uint32)
  ok&=rank<8
  k+=rank*np.uint32(pow9)
  mass+=np.where(rank>0,np.left_shift(np.uint32(1),rank),0).astype(np.uint16)
 return k,ok,mass
def old_query(keys,layer):
 if layer not in old:return np.zeros(len(keys),dtype=bool),np.zeros(len(keys),dtype=np.uint16)
 seeds,sigs,rates=old[layer]
 q=mix(keys)%B[layer]
 idx=mix(keys^seeds[q].astype(np.uint32))%L[layer]
 expected=((keys+(keys>>8)+(keys>>16)+(keys>>24))&255).astype(np.uint8)
 return sigs[idx]==expected,rates[idx]
def bookfiles():
 fs=[]
 for f in a.tables.glob('L3f_256_*.book'):
  m=re.fullmatch(r'L3f_256_(\d+)\.book',f.name)
  if m:fs.append((int(m.group(1)),f))
 return sorted(fs)
files=bookfiles()
if not files:raise SystemExit('no solved .book layers')
def chunks(layer,f,compare=False):
 if f.stat().st_size%12:raise RuntimeError('not packed uint32 '+str(f))
 x=np.memmap(f,dtype=DT,mode='r')
 for start in range(0,len(x),1_000_000):
  part=x[start:start+1_000_000]
  val=part['success'];boards=part['board']
  keep=(val>=int(a.min_rate*SCALE)) & (val<=SCALE) & ((boards&MASK)==MASK)
  if not np.any(keep):continue
  val=val[keep];boards=boards[keep]
  k,ok,mass=encode(boards)
  # exclude already-successful rank 8, retain compatible layers with existing type 256.
  ok&=(mass==8+2*layer)&(mass<256)
  k=k[ok];val=val[ok]
  if not len(k):continue
  hit,rate=old_query(k,layer)
  if compare and np.any(hit):
   exact=val[hit].astype(np.float64)/SCALE
   prior=.75+(rate[hit].astype(np.float64)/65535)*(.99999-.75)
   stats['old_signature_matches']+=len(exact)
   stats['old_matches_within_0_01']+=int(np.count_nonzero(np.abs(exact-prior)<=.01))
  # 8-bit fingerprints can false-positive; exclude every matching slot.
  k=k[~hit];val=val[~hit]
  if len(k):yield k,val
stats={'old_signature_matches':0,'old_matches_within_0_01':0}
counts={}
for layer,f in files:
 n=sum(len(k) for k,v in chunks(layer,f,compare=True))
 if n:counts[layer]=n
 print('eligible',layer,n,flush=True)
total=sum(counts.values())
if total<CAP and not a.pilot_rows:raise SystemExit(f'insufficient computed eligible records: {total}, required {CAP}; no padding')
# Balance layers; cap by actual availability and assign remaining slots deterministically.
cap=min(CAP,total);quota={k:0 for k in counts}
remaining=cap
while remaining:
 active=[k for k in counts if quota[k]<counts[k]]
 take=max(1,remaining//len(active))
 for k in active:
  v=min(take,remaining,counts[k]-quota[k]);quota[k]+=v;remaining-=v
  if not remaining:break
allkeys=[];allrates=[]
for layer,f in files:
 q=quota.get(layer,0)
 if not q:continue
 k0=np.empty(0,np.uint32);v0=np.empty(0,np.uint32)
 for k,v in chunks(layer,f):
  k0=np.concatenate((k0,k));v0=np.concatenate((v0,v))
  if len(k0)>q:
   # rank by stable hash. Keys break hash ties.
   priority=(mix(k0^np.uint32(0x65536256)).astype(np.uint64)<<32)|k0.astype(np.uint64)
   idx=np.argpartition(priority,q-1)[:q]
   k0=k0[idx];v0=v0[idx]
 if len(k0)!=q:raise RuntimeError('quota mismatch')
 allkeys.append(k0);allrates.append(((v0.astype(np.uint64)*65535+SCALE//2)//SCALE).astype(np.uint16))
 print('selected',layer,q,flush=True)
keys=np.concatenate(allkeys);rates=np.concatenate(allrates);o=np.argsort(keys);keys=keys[o];rates=rates[o]
assert len(keys)==cap and np.all(keys[1:]>keys[:-1]),'duplicate exact key'
# independently reconstruct each sampled board and look up its authoritative value in its source layer.
sample_idx=np.linspace(0,len(keys)-1,min(1000,len(keys)),dtype=int)
bmap=dict(files)
for layer in sorted(quota):
 ref=[]
 for i in sample_idx:
  key=int(keys[i]);b=int(MASK);mass=0
  for off in OFFSETS:
   d=key%9;key//=9;b|=d<<off;mass+=0 if d==0 else 1<<d
  if (mass-8)//2==layer:ref.append((b,int(rates[i])))
 if not ref:continue
 x=np.memmap(bmap[layer],dtype=DT,mode='r')
 b=np.asarray([v[0] for v in ref],dtype=np.uint64)
 r=np.asarray([v[1] for v in ref],dtype=np.uint16)
 j=np.searchsorted(x['board'],b)
 assert np.all(j<len(x)) and np.array_equal(x['board'][j],b),'missing source key'
 v=x['success'][j].astype(np.uint64)
 assert np.array_equal(((v*65535+SCALE//2)//SCALE).astype(np.uint16),r)
payload=struct.pack('<8sII',MAGIC,1,len(keys))+keys.astype('<u4').tobytes()+rates.astype('<u2').tobytes()
assert len(payload)+OLD_BYTES<=a.budget_mib*2**20
raw=a.out/'egtb-extension-256.bin';raw.write_bytes(payload)
gz=a.out/'egtb-extension-256.bin.gz';gz.write_bytes(gzip.compress(payload,compresslevel=9,mtime=0))
h=lambda b:hashlib.sha256(b).hexdigest()
manifest={'format':'EGTBX256/v1','upstream':'game-difficulty/2048EndgameTablebase@02a13cfd15d381a97c0b2de2020ceb6a0fbe4309','native_release':'v13.6.1','formation':'L3f','target':256,'spawn_rate4':.1,'extra_steps':48,'success_dtype':'uint32','source_scale':SCALE,'min_success':a.min_rate,'old_bytes':OLD_BYTES,'records':len(keys),'raw_bytes':len(payload),'total_uncompressed_data_bytes':len(payload)+OLD_BYTES,'gzip_bytes':gz.stat().st_size,'raw_sha256':h(payload),'gzip_sha256':h(gz.read_bytes()),'candidate_records':total,'layer_quotas':quota,'checks':{'sampled_source_records':len(sample_idx),**stats},'selection':'layer-balanced deterministic hash selection; old signature hits excluded; no padding'}
(a.out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps({k:v for k,v in manifest.items() if k!='layer_quotas'}),flush=True)
