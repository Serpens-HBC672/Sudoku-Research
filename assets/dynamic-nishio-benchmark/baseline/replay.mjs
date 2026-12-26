import {loadOracle} from './wasm-migration/tests/load-oracle.mjs';
import {writeFileSync,appendFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
const mode=process.argv[2]||'interleaved';
if(!['interleaved','deferred'].includes(mode)) throw Error('mode');
const BUDGET=6790, puzzle='000000012000000003002300400001800005060070800000009000008500000900040500470006000', expected='839465712146782953752391486391824675564173829287659341628537194913248567475916238';
const toGrid=s=>Array.from({length:9},(_,r)=>Array.from(s.slice(r*9,r*9+9),Number));
const given=toGrid(puzzle), grid=toGrid(puzzle), oracle=await loadOracle();
let masks=Array.from(oracle.candidateMasksForGrid(grid));
const trace=[], sums={dynamic:0,naked:0,calls:0,peak:0,eliminations:0,searchMs:0,nsMs:0,failedCalls:0,failedMs:0};
const out=mode+'.json', log=mode+'.jsonl';
let status='running',phase=mode==='deferred'?'eliminate':'interleaved',started=performance.now();
const digits=n=>{let ds=[];for(let d=1;d<=9;d++)if(n&(1<<(d-1)))ds.push(d);return ds};
const validate=()=>{
 for(let i=0;i<81;i++){
   const r=Math.floor(i/9),c=i%9,d=Number(expected[i]);
   if(grid[r][c] && grid[r][c]!==d) throw Error('wrong fill '+i);
   if(!grid[r][c] && !(masks[i]&(1<<(d-1)))) throw Error('true digit lost '+i);
 }
};
const save=()=>writeFileSync(out,JSON.stringify({mode,puzzle,expected,status,phase,budget:BUDGET,wallMs:performance.now()-started,sums,remaining:grid.flat().filter(x=>!x).length,grid:grid.flat().join(''),masks,trace},null,2));
writeFileSync(log,'');validate();save();
for(let step=1;step<=800;step++){
 if(grid.flat().every(Boolean)){status=grid.flat().join('')===expected?'solved':'wrong';break}
 let finding=null, calls=0, ms=0, kind='',beforeGrid=grid.flat().join(''),beforeMasks=masks.slice();
 const naked=()=>{const t=performance.now();const f=oracle.findTechniqueFromMasks('nakedSingle',grid,masks,given,null);ms=performance.now()-t;sums.nsMs+=ms;return f};
 if(phase==='eliminate'&&masks.every((m,i)=>grid[Math.floor(i/9)][i%9]||digits(m).length===1)) phase='finish';
 if(phase!=='eliminate') { finding=naked(); if(finding) kind='naked'; }
 if(!finding&&phase!=='finish'){
  const t=performance.now();
  const result=oracle.findDynamicNishioFromMasks(grid,masks,BUDGET);
  ms=performance.now()-t;calls=result.budgetCalls;sums.calls+=calls;sums.peak=Math.max(calls,sums.peak);sums.searchMs+=ms;
  finding=result.finding;
  if(finding) kind='dynamic';
  else{
   sums.failedCalls+=calls;sums.failedMs+=ms;
   appendFileSync(log,JSON.stringify({step,kind:'no-dfc',calls,ms,grid:beforeGrid,masks:beforeMasks})+'\n');
   if(phase==='eliminate'){phase='finish';finding=naked();if(finding){kind='naked';calls=0;}}
   if(!finding){status='stalled';break}
  }
 }
 if(!finding){status='stalled';break}
 if(kind==='naked'){
  if(finding.technique!=='nakedSingle'||finding.actionType!=='fill')throw Error('wrong technique');
  const {r,c,digit}=finding,i=r*9+c;
  if(grid[r][c]!==0||masks[i]!==1<<(digit-1))throw Error('invalid single');
  grid[r][c]=digit;
  const raw=oracle.candidateMasksForGrid(grid);
  masks=masks.map((m,j)=>m&raw[j]);sums.naked++;
 } else {
  if(finding.technique!=='dynamicNishioChain'||finding.actionType!=='eliminate'||finding.eliminations.length!==1)throw Error('wrong technique');
  for(const {r,c,digit} of finding.eliminations){const i=r*9+c,b=1<<(digit-1);if(grid[r][c]||!(masks[i]&b))throw Error('nonprogress');masks[i]&=~b;sums.eliminations++}
  sums.dynamic++;
 }
 validate();
 const rec={step,kind,calls,ms,finding,beforeGrid,beforeMasks,afterGrid:grid.flat().join(''),afterMasks:masks.slice(),remaining:grid.flat().filter(x=>!x).length,candidates:masks.reduce((s,m)=>s+digits(m).length,0)};
 trace.push(rec);appendFileSync(log,JSON.stringify(rec)+'\n');save();
 console.log(step,kind,kind==='dynamic'?JSON.stringify(finding.eliminations):[finding.r+1,finding.c+1,finding.digit], 'calls='+calls,'ms='+ms.toFixed(2),'remaining='+rec.remaining,'candidates='+rec.candidates,'totalSec='+((performance.now()-started)/1000).toFixed(2));
}
if(status==='running')status='step_limit';
validate();save();console.log(JSON.stringify({mode,status,sums,wallMs:performance.now()-started,grid:grid.flat().join(''),remaining:grid.flat().filter(x=>!x).length}));
