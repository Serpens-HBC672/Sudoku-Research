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
// Precompute every possible 9-bit confinement classification (not a puzzle cache).
// 255 denotes no eligible group (including single positions).
const GCLASS=new Uint8Array(512).fill(255),CCLASS=new Uint8Array(512).fill(255);
for(let m=1;m<=FULL;m++)if(POP[m]>=2)for(let q=0;q<3;q++){
 if(!(m&~GROUP[q]))GCLASS[m]=q;
 if(!(m&~BOXCOL[q]))CCLASS[m]=q;
}
const PR=new Uint8Array(27),PC=new Uint8Array(27),CL=new Uint8Array(54);
for(let b=0;b<9;b++)for(let q=0;q<3;q++){PR[b*3+q]=(b/3|0)*3+q;PC[b*3+q]=9+(b%3)*3+q;}
for(let u=0;u<18;u++)for(let q=0;q<3;q++)CL[u*3+q]=18+(u<9?(u/3|0)*3+q:q*3+((u-9)/3|0));
const BUCKET=new Uint8Array(810),LENGTH=new Uint8Array(10);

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
  this.t=new Uint16Array(81);this.f=new Uint16Array(81);this.ns=new Uint32Array(3);this.hs=new Uint32Array(8);this.bad=false;
 }
 // Build unit positions exactly once from a fresh real-grid position.
 rebuild(g,m){
  this.g.set(g);this.m.set(m);this.u.fill(0);this.p.fill(0);this.t.fill(0);this.f.fill(0);this.ns.fill(0);this.hs.fill(0);this.bad=false;
  for(let i=0;i<81;i++)if(g[i]){
   let bit=BIT[g[i]-1];this.p[R[i]]|=bit;this.p[9+C[i]]|=bit;this.p[18+B[i]]|=bit;
  }
  for(let i=0;i<81;i++)if(!g[i]){
   let x=this.m[i]&~(this.p[R[i]]|this.p[9+C[i]]|this.p[18+B[i]]);
   this.m[i]=x;
   if(!x)this.bad=true;
   if(POP[x]===1)this.ns[i>>>5]|=1<<(i&31);
   while(x){let d=FIRST[x];x&=x-1;this.u[U0[i]+d]|=P0[i];this.u[U1[i]+d]|=P1[i];this.u[U2[i]+d]|=P2[i];}
  }
  for(let u=0;u<27;u++)for(let d=0;d<9;d++)if(!(this.p[u]&BIT[d])){let q=u*9+d,x=this.u[q];if(!x)this.bad=true;else if(POP[x]===1)this.hs[q>>>5]|=1<<(q&31);}
 }
 // Branch-copy is native bulk TypedArray.set of derived state; all masks are
 // already consistent with the parent. Reset local fact history each branch.
 cloneFrom(s){
  this.g.set(s.g);this.m.set(s.m);this.u.set(s.u);this.p.set(s.p);
  this.t.fill(0);this.f.fill(0);this.ns.set(s.ns);this.hs.set(s.hs);this.bad=s.bad;
 }
 clearUnit(i,d){
  const u=this.u,p=this.p,bit=BIT[d];
  let a=U0[i]+d,b=U1[i]+d,c=U2[i]+d;
  const x=u[a]&~P0[i],y=u[b]&~P1[i],z=u[c]&~P2[i];
  u[a]=x;u[b]=y;u[c]=z;
  // A candidate deletion removes exactly one bit. Only transitions to
  // singleton/zero can change the hidden-single index.
  const hs=this.hs;
  if(!(x&(x-1))){const pa=p[R[i]]&bit,aa=1<<(a&31);if(x&&!pa)hs[a>>>5]|=aa;else{hs[a>>>5]&=~aa;if(!x&&!pa)this.bad=true;}}
  if(!(y&(y-1))){const pb=p[9+C[i]]&bit,bb=1<<(b&31);if(y&&!pb)hs[b>>>5]|=bb;else{hs[b>>>5]&=~bb;if(!y&&!pb)this.bad=true;}}
  if(!(z&(z-1))){const pc=p[18+B[i]]&bit,cc=1<<(c&31);if(z&&!pc)hs[c>>>5]|=cc;else{hs[c>>>5]&=~cc;if(!z&&!pc)this.bad=true;}}
 }
 clear(i,d){
  const bit=BIT[d],m=this.m[i];
  if(!(m&bit))return;
  this.m[i]=m&~bit;
  if(POP[this.m[i]]===1)this.ns[i>>>5]|=1<<(i&31);else this.ns[i>>>5]&=~(1<<(i&31));
  if(!this.m[i])this.bad=true;
  this.clearUnit(i,d);
 }
 place(i,d){
  const bit=BIT[d],old=this.m[i];
  this.p[R[i]]|=bit;this.p[9+C[i]]|=bit;this.p[18+B[i]]|=bit;
  let m=old;while(m){const dd=FIRST[m];m&=m-1;this.clearUnit(i,dd);}
  this.m[i]=0;this.g[i]=d+1;this.ns[i>>>5]&=~(1<<(i&31));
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
 const ns=s.ns;
 for(let j=0;j<3;j++){let x=ns[j];if(x){let i=(j<<5)+31-Math.clz32(x&-x);return s.markTrue(i,FIRST[s.m[i]])?1:-1;}}
 return 0;
}
function hidden(s){
 const hs=s.hs;
 for(let j=0;j<8;j++){let x=hs[j];if(x){let q=(j<<5)+31-Math.clz32(x&-x),u=q/9|0,d=q%9;return s.markTrue(CELLS[u*9+FIRST[s.u[q]]],d)?1:-1;}}
 return 0;
}
function locked(s){
 const ud=s.u;
 for(let b=0;b<9;b++){
  const base=(18+b)*9, rowOutside=FULL^GROUP[b%3], colOutside=FULL^GROUP[b/3|0];
  for(let d=0;d<9;d++){
   const pos=ud[base+d],rg=GCLASS[pos],cg=CCLASS[pos];
   if(rg!==255){const u=PR[b*3+rg],targets=ud[u*9+d]&rowOutside;if(targets)return removePositions(s,u,targets,d);}
   if(cg!==255){const u=PC[b*3+cg],targets=ud[u*9+d]&colOutside;if(targets)return removePositions(s,u,targets,d);}
  }
 }
 for(let u=0;u<18;u++){
  const outside=FULL^(u<9?GROUP[u%3]:BOXCOL[u%3]),base=u*9;
  for(let d=0;d<9;d++){
   const q=GCLASS[ud[base+d]];
   if(q!==255){const b=CL[u*3+q],targets=ud[b*9+d]&outside;if(targets)return removePositions(s,b,targets,d);}
  }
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
 if(calls>LIMIT)return 0;
 LENGTH.fill(0);
 for(let i=0;i<81;i++)if(!s.g[i]){let n=POP[s.m[i]];if(n)BUCKET[n*81+LENGTH[n]++]=i;}
 for(let n=1;n<=9;n++)for(let j=0;j<LENGTH[n];j++){
  let i=BUCKET[n*81+j],m=s.m[i];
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
  writeFileSync(new URL('experiments/optimized-transition-fail.tsv',baseURL),result);throw Error('trace mismatch step '+(i+1)+' actual '+actual[i]+' expected '+expected[i]);
 }
 if(x===0)writeFileSync(new URL('experiments/optimized-transition.tsv',baseURL),result);
 console.log(JSON.stringify({...r,run:x+1,traceMatch:true}));
}
