import {instantiateCore, loadPosition, runDynamicNishioFinder, runStandaloneTechniqueFinder} from '../../wasm-migration/bridge/assembly-core.mjs';
import {performance} from 'node:perf_hooks';
const puzzle='000000012000000003002300400001800005060070800000009000008500000900040500470006000';
const core=await instantiateCore(new URL('../../wasm-migration/build/sudoku-techniques.wasm',import.meta.url));
const budget=6790, grid=puzzle.split('').map(Number), trace=[];
function peers(i,j){return i!==j&&(Math.floor(i/9)===Math.floor(j/9)||i%9===j%9||(Math.floor(i/27)===Math.floor(j/27)&&Math.floor(i%9/3)===Math.floor(j%9/3)))}
function rawMasks(){return grid.map((v,i)=>{if(v)return 0;let used=0;for(let j=0;j<81;j++)if(grid[j]&&peers(i,j))used|=1<<(grid[j]-1);return 511&~used;})}
let masks=rawMasks(),count=0,eliminations=0,fills=0,totalCalls=0,peak=0,phase=false,status='stalled';
const start=performance.now();
while(grid.some(v=>!v) && count<800){
 if(!phase&&masks.every((m,i)=>grid[i]||(m!==0&&(m&(m-1))===0))) phase=true;
 const g=Array.from({length:9},(_,r)=>grid.slice(r*9,r*9+9));loadPosition(core,g,masks);
 let f,calls=0,kind;
 if(!phase){let res=runDynamicNishioFinder(core,budget);f=res.finding;calls=res.budgetCalls;totalCalls+=calls;peak=Math.max(peak,calls);if(!f){phase=true;continue;}kind='E';}
 else{f=runStandaloneTechniqueFinder(core,0);if(!f)break;kind='F';}
 let i,d;
 if(kind==='E'){if(f.technique!=='dynamicNishioChain'||f.eliminations.length!==1)throw Error('wrong technique');let a=f.eliminations[0];i=9*a.r+a.c;d=a.digit;if(grid[i]||!(masks[i]&(1<<(d-1))))throw Error('invalid action');masks[i]&=~(1<<(d-1));eliminations++;}
 else{if(f.technique!=='nakedSingle')throw Error('wrong technique');i=9*f.r+f.c;d=f.digit;if(grid[i]||masks[i]!==1<<(d-1))throw Error('invalid fill');grid[i]=d;let raw=rawMasks();masks=masks.map((m,i)=>m&raw[i]);fills++;}
 trace.push([++count,kind,i,d,calls,grid.join(''),masks.slice()]);
}
if(grid.every(Boolean))status='solved';
const seconds=(performance.now()-start)/1000;
for(const t of trace) console.log(t.join('\t'));
console.error(JSON.stringify({status,seconds,eliminations,fills,totalCalls,peak,solution:grid.join('')}));
