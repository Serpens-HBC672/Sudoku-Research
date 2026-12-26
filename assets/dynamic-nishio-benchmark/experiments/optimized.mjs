// Fixed-trace, pure ECMAScript Dynamic Nishio study. No WASM/native addon,
// answer lookup, result caching, changed candidate enumeration, or fallback.
// Reuses the same 9-bit rules/order; only computation and storage are tightened.
import {readFileSync,writeFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
const baseURL=new URL('../',import.meta.url);
const PUZZLE='000000012000000003002300400001800005060070800000009000008500000900040500470006000';
const FULL=511,LIMIT=6790,ROUND_LIMIT=200;
const POP=new Uint8Array(512),FIRST=new Uint8Array(512);
for(let m=1;m<=FULL;m++){POP[m]=POP[m>>>1]+(m&1);FIRST[m]=31-Math.clz32(m&-m);}
const BIT=new Uint16Array(9);for(let n=0;n<9;n++)BIT[n]=1<<n;
const CELLS=new Uint8Array(243),R=new Uint8Array(81),C=new Uint8Array(81),B=new Uint8Array(81);
const U0=new Uint8Array(81),U1=new Uint8Array(81),U2=new Uint8Array(81);
const P0=new Uint16Array(81),P1=new Uint16Array(81),P2=new Uint16Array(81);
const PEER=new Uint8Array(1620);
for(let i=0;i<81;i++){
 let r=i/9|0,c=i%9,b=(r/3|0)*3+(c/3|0),p=r%3*3+c%3;
 R[i]=r;C[i]=c;B[i]=b;U0[i]=r*9;U1[i]=(9+c)*9;U2[i]=(18+b)*9;
 P0[i]=BIT[c];P1[i]=BIT[r];P2[i]=BIT[p];
 CELLS[r*9+c]=i;CELLS[(9+c)*9+r]=i;CELLS[(18+b)*9+p]=i;
}
for(let i=0;i<81;i++){
 let p=i*20;
 for(let j=0;j<81;j++)if(i!==j&&(R[i]===R[j]||C[i]===C[j]||B[i]===B[j]))PEER[p++]=j;
 if(p!==(i+1)*20)throw Error('geometry');
}
const GROUP=new Uint16Array([7,56,448]), BOXCOL=new Uint16Array([73,146,292]);
// All subsets precomputed in the archived lexicographic combination order.
// Combinations are geometry only; no puzzle-dependent deductions are cached.
const PAIR=new Array(512),TRIPLE=new Array(512);
for(let m=0;m<=FULL;m++){
 let a=[],b=[];
 for(let x=0;x<9;x++)if(m&BIT[x])for(let y=x+1;y<9;y++)if(m&BIT[y]){
  let v=BIT[x]|BIT[y];a.push(v);
  for(let z=y+1;z<9;z++)if(m&BIT[z])b.push(v|BIT[z]);
 }
 PAIR[m]=Uint16Array.from(a);TRIPLE[m]=Uint16Array.from(b);
}
class State{
 constructor(){
  this.g=new Uint8Array(81);this.m=new Uint16Array(81);
  this.u=new Uint16Array(243);this.p=new Uint16Array(27);
  this.t=new Uint16Array(81);this.f=new Uint16Array(81);this.bad=false;
 }
 // Build unit positions exactly once from a fresh real-grid position.
 rebuild(g,m){
  this.g.set(g);this.m.set(m);this.u.fill(0);this.p.fill(0);this.t.fill(0);this.f.fill(0);this.bad=false;
  for(let i=0;i<81;i++)if(g[i]){
   let bit=BIT[g[i]-1];this.p[R[i]]|=bit;this.p[9+C[i]]|=bit;this.p[18+B[i]]|=bit;
  }
  for(let i=0;i<81;i++)if(!g[i]){
   let x=this.m[i]&~(this.p[R[i]]|this.p[9+C[i]]|this.p[18+B[i]]);
   this.m[i]=x;
   if(!x)this.bad=true;
   while(x){let d=FIRST[x];x&=x-1;this.u[U0[i]+d]|=P0[i];this.u[U1[i]+d]|=P1[i];this.u[U2[i]+d]|=P2[i];}
  }
  for(let u=0;u<27;u++)for(let d=0;d<9;d++)if(!(this.p[u]&BIT[d])&&!this.u[u*9+d])this.bad=true;
 }
 // Branch-copy is native bulk TypedArray.set of derived state; all masks are
 // already consistent with the parent. Reset local fact history each branch.
 cloneFrom(s){
  this.g.set(s.g);this.m.set(s.m);this.u.set(s.u);this.p.set(s.p);
  this.t.fill(0);this.f.fill(0);this.bad=s.bad;
 }
 clearUnit(i,d){
  const u=this.u,p=this.p,bit=BIT[d];
  let a=U0[i]+d,b=U1[i]+d,c=U2[i]+d;
  const x=u[a]&~P0[i],y=u[b]&~P1[i],z=u[c]&~P2[i];
  u[a]=x;u[b]=y;u[c]=z;
  if((!x&&!(p[R[i]]&bit))||(!y&&!(p[9+C[i]]&bit))||(!z&&!(p[18+B[i]]&bit)))this.bad=true;
 }
 clear(i,d){
  const bit=BIT[d],m=this.m[i];
  if(!(m&bit))return;
  this.m[i]=m&~bit;
  if(!this.m[i])this.bad=true;
  this.clearUnit(i,d);
 }
 place(i,d){
  const bit=BIT[d],old=this.m[i];
  this.p[R[i]]|=bit;this.p[9+C[i]]|=bit;this.p[18+B[i]]|=bit;
  let m=old;while(m){const dd=FIRST[m];m&=m-1;this.clearUnit(i,dd);}
  this.m[i]=0;this.g[i]=d+1;
  for(let j=i*20,end=j+20;j<end;j++){let p=PEER[j];if(!this.g[p])this.clear(p,d);}
 }
 markTrue(i,d){
  let b=BIT[d];
  if(this.t[i]&b)return true;
  if(this.f[i]&b)return false;
  if(this.g[i])return this.g[i]===d+1;
  if(!(this.m[i]&b))return false;
  this.t[i]|=b;this.place(i,d);return true;
 }
 markFalse(i,d){
  let b=BIT[d];
  if(this.f[i]&b)return true;
  if(this.t[i]&b)return false;
  if(this.g[i])return true;
  this.f[i]|=b;this.clear(i,d);return true;
 }
}
const root=new State(),outer=new State(),inner=new State();
let calls=0;
// Finder status: 0 no hit, 1 action applied, -1 immediate fact contradiction.
// Check monotonic cell/unit exhaustion after a complete selected action, as
// in the oracle's touched check. Exhaustion flag never gains false positives
// from a placement: placed bits are installed before removing its positions.
function removeMask(s,i,m){
 while(m){let d=FIRST[m];m&=m-1;if(!s.markFalse(i,d))return -1;}return 1;
}
function removePositions(s,u,pos,d){
 while(pos){let j=FIRST[pos];pos&=pos-1;if(!s.markFalse(CELLS[u*9+j],d))return -1;}return 1;
}
function naked(s){
 const m=s.m,g=s.g;
 for(let i=0;i<81;i++){let x=m[i];if(!g[i]&&x&&!(x&(x-1)))return s.markTrue(i,FIRST[x])?1:-1;}
 return 0;
}
function hidden(s){
 const ud=s.u,p=s.p;
 for(let u=0;u<27;u++)for(let d=0;d<9;d++)if(!(p[u]&BIT[d])){
  let x=ud[u*9+d];if(x&&!(x&(x-1)))return s.markTrue(CELLS[u*9+FIRST[x]],d)?1:-1;
 }
 return 0;
}
function locked(s){
 const ud=s.u;
 for(let b=0;b<9;b++)for(let d=0;d<9;d++){
  const pos=ud[(18+b)*9+d];if(POP[pos]<2)continue;
  const i=CELLS[(18+b)*9+FIRST[pos]],r=R[i],c=C[i];
  if(!(pos&~GROUP[r%3])){const targets=ud[r*9+d]&~GROUP[b%3];if(targets)return removePositions(s,r,targets,d);}
  if(!(pos&~BOXCOL[c%3])){const targets=ud[(9+c)*9+d]&~GROUP[b/3|0];if(targets)return removePositions(s,9+c,targets,d);}
 }
 for(let u=0;u<18;u++)for(let d=0;d<9;d++){
  const pos=ud[u*9+d];if(POP[pos]<2)continue;
  if(pos&~GROUP[FIRST[pos]/3|0])continue;
  const i=CELLS[u*9+FIRST[pos]],b=B[i],outside=u<9?~GROUP[R[i]%3]:~BOXCOL[C[i]%3];
  const targets=ud[(18+b)*9+d]&outside;if(targets)return removePositions(s,18+b,targets,d);
 }
 return 0;
}
function nakedSubset(s,k){
 const mm=s.m,table=k===2?PAIR:TRIPLE;
 for(let u=0;u<27;u++){
  let eligible=0,base=u*9;
  for(let j=0;j<9;j++){let n=POP[mm[CELLS[base+j]]];if(n>=2&&n<=k)eligible|=BIT[j];}
  const combos=table[eligible];
  for(let q=0;q<combos.length;q++){
   const sel=combos[q];let x=sel,union=0;
   while(x){union|=mm[CELLS[base+FIRST[x]]];x&=x-1;}
   if(POP[union]!==k)continue;
   let changed=0,others=FULL^sel;
   while(others){let i=CELLS[base+FIRST[others]],m=mm[i]&union;others&=others-1;
    if(m){changed=1;if(removeMask(s,i,m)<0)return -1;}
   }
   if(changed)return 1;
  }
 }
 return 0;
}
function hiddenSubset(s,k){
 const ud=s.u,p=s.p,mm=s.m,table=k===2?PAIR:TRIPLE;
 for(let u=0;u<27;u++){
  let eligible=0,base=u*9;
  for(let d=0;d<9;d++)if(!(p[u]&BIT[d])){let n=POP[ud[base+d]];if(n>=2&&n<=k)eligible|=BIT[d];}
  const combos=table[eligible];
  for(let q=0;q<combos.length;q++){
   const sel=combos[q];let x=sel,union=0;
   while(x){union|=ud[base+FIRST[x]];x&=x-1;}
   if(POP[union]!==k)continue;
   // Same digit-then-position insertion order as legacy Set of cell keys.
   let seen=0,changed=0;x=sel;
   while(x){let y=ud[base+FIRST[x]]&~seen;x&=x-1;seen|=y;
    while(y){let i=CELLS[base+FIRST[y]],m=mm[i]&~sel;y&=y-1;if(m){changed=1;if(removeMask(s,i,m)<0)return -1;}}
   }
   if(changed)return 1;
  }
 }
 return 0;
}
function fish(s,k){
 const ud=s.u,table=k===2?PAIR:TRIPLE;
 for(let d=0;d<9;d++)for(let t=0;t<2;t++){
  const offset=t*9,opposite=(1-t)*9;
  let eligible=0;for(let j=0;j<9;j++){let n=POP[ud[(offset+j)*9+d]];if(n>=2&&n<=k)eligible|=BIT[j];}
  const combos=table[eligible];
  for(let q=0;q<combos.length;q++){
   const sel=combos[q];let x=sel,union=0;
   while(x){union|=ud[(offset+FIRST[x])*9+d];x&=x-1;}
   if(POP[union]!==k)continue;
   // Preserve base/cover insertion order (not numeric sorting of cover).
   let seen=0,changed=0;x=sel;
   while(x){let y=ud[(offset+FIRST[x])*9+d]&~seen;x&=x-1;seen|=y;
    while(y){let cover=FIRST[y],targets=ud[(opposite+cover)*9+d]&~sel;y&=y-1;
     if(targets){changed=1;if(removePositions(s,opposite+cover,targets,d)<0)return -1;}
    }
   }
   if(changed)return 1;
  }
 }
 return 0;
}
function nested(s){
 // Stable counting sort implicit enumeration: ascending cardinality then
 // row-major cell/digit, mathematically identical to the oracle's stable sort.
 if(calls>LIMIT)return 0;
 for(let n=1;n<=9;n++)for(let i=0;i<81;i++)if(!s.g[i]&&POP[s.m[i]]===n){
  let m=s.m[i];
  while(m){let d=FIRST[m];m&=m-1;if(calls>LIMIT)return 0;
   if(propagate(s,inner,i,d,false))return s.markFalse(i,d)?1:-1;
  }
 }
 return 0;
}
function propagate(base,s,i,d,dynamic){
 if(++calls>LIMIT)return false;
 s.cloneFrom(base);
 if(!s.markTrue(i,d))return true;
 for(let guard=0;guard<ROUND_LIMIT;guard++){
  let r=naked(s)||hidden(s)||locked(s);
  if(!r&&dynamic)r=nakedSubset(s,2)||hiddenSubset(s,2)||nakedSubset(s,3)||hiddenSubset(s,3)||fish(s,2)||fish(s,3)||nested(s);
  if(!r)break;
  if(r<0||s.bad)return true;
 }
 return false;
}
function dynamicNishio(g,m){
 calls=0;root.rebuild(g,m);
 for(let i=0;i<81;i++)if(!g[i]){
  let x=m[i];while(x){let d=FIRST[x];x&=x-1;if(propagate(root,outer,i,d,true))return i*9+d;}
 }
 return -1;
}
function initialMasks(g){
 let p=new Uint16Array(27),m=new Uint16Array(81);
 for(let i=0;i<81;i++)if(g[i]){let bit=BIT[g[i]-1];p[R[i]]|=bit;p[9+C[i]]|=bit;p[18+B[i]]|=bit;}
 for(let i=0;i<81;i++)if(!g[i])m[i]=FULL&~(p[R[i]]|p[9+C[i]]|p[18+B[i]]);
 return m;
}
function solve(puzzle){
 const g=Uint8Array.from(puzzle,Number),m=initialMasks(g),trace=[];
 let count=0,total=0,peak=0,elim=0,fill=0,phase=false;
 const t0=performance.now();
 while(fill+21<81&&count<800){
  if(!phase){phase=true;for(let i=0;i<81;i++)if(!g[i]&&POP[m[i]]!==1){phase=false;break;}}
  let i,d,k,used=0;
  if(!phase){const f=dynamicNishio(g,m);if(f<0)throw Error('stalled at '+count);i=f/9|0;d=f%9;used=calls;total+=used;peak=Math.max(peak,used);m[i]&=~BIT[d];elim++;k='E';}
  else {for(i=0;i<81;i++)if(!g[i]&&POP[m[i]]===1)break;if(i===81)throw Error('single stall');d=FIRST[m[i]];g[i]=d+1;m[i]=0;
   for(let j=i*20,end=j+20;j<end;j++)m[PEER[j]]&=~BIT[d];fill++;k='F';}
  trace.push([++count,k,i,d+1,used,g.slice(),m.slice()]);
 }
 const seconds=(performance.now()-t0)/1000;
 return {seconds,elim,fill,counts:total,peak,trace};
}
const reference=readFileSync(new URL('canonical.tsv',baseURL),'utf8');
const runs=Number(process.argv[2]||1);
for(let x=0;x<runs;x++){
 const {trace,...r}=solve(PUZZLE);
 const result=trace.map(t=>[...t.slice(0,5),t[5].join(''),t[6].join(',')].join('\t')).join('\n')+'\n';
 if(result!==reference){
  const actual=result.split('\n'),expected=reference.split('\n');let i=0;while(i<actual.length&&actual[i]===expected[i])i++;
  writeFileSync(new URL('experiments/optimized-fail.tsv',baseURL),result);throw Error('trace mismatch step '+(i+1)+' actual '+actual[i]+' expected '+expected[i]);
 }
 if(x===0)writeFileSync(new URL('experiments/optimized.tsv',baseURL),result);
 console.log(JSON.stringify({...r,run:x+1,traceMatch:true}));
}
