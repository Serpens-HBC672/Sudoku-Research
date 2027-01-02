'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const {performance}=require('node:perf_hooks');
const html=fs.readFileSync(path.resolve(__dirname,'../../2048-Operation-65536-Plus.html'),'utf8');
const scripts=[...html.matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)];
const src=scripts.find(m=>m[2].includes('function AI2048Kit(cfg)'))[2];
// Extract the original JS oracle independently of any browser/WASM adapter.
const start=src.indexOf('function AI2048Kit(cfg)'), end=src.indexOf("if(typeof module !== 'undefined') module.exports = AI2048Kit;",start);
if(end<0) throw Error('Cannot locate JS oracle boundary');
const makeJS=new Function('performance',src.slice(start,end)+';return AI2048Kit;')(performance);
const wasmPath=process.argv[2]||path.join(__dirname,'target/wasm32-unknown-unknown/release/operation_heuristic.wasm');
const corpus=['1000000000000001','1234000010000010','0000234501262367','f000123402343456','fedcba9876541100','fedcba0098765432','eeddcba987654300'];
const dirs=['up','down','left','right'];
const pack=(b)=>Array.from({length:4},(_,r)=>b.slice(r*4,r*4+4).reduce((n,v,c)=>n|v<<(c*5),0));
const board=h=>Array.from(h,x=>parseInt(x,16));
const ct=()=>performance.now();
const median=a=>a.sort((a,b)=>a-b)[Math.floor(a.length/2)];
(async()=>{
 let t=ct();const js=makeJS();const jInit=ct()-t;
 t=ct();const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasmPath));const w=instance.exports;w.init();const wInit=ct()-t;
 const rSearch=(rows,budget)=>{let dir=w.search(...rows,budget);return {dir:dir===-1?null:dirs[dir],depth:w.result_depth(),nodes:w.result_nodes(),value:w.result_value(),ttHits:w.result_tt_hits(),forced:!!w.result_forced()}};
 const jSearch=(rows,budget)=>{const r=js.bestMove(rows,1,{nodeBudget:budget});return {...r,ttHits:r.ttHits||0,forced:!!r.forced}};
 function check(rows,budget,label){let j=jSearch(rows,budget),r=rSearch(rows,budget);assert.deepEqual(r,j,label);return j}
 console.log(JSON.stringify({engine:'Node direct function realm',node:process.version,initJsMs:jInit,initWasmMs:wInit,wasmBytes:fs.statSync(wasmPath).size}));
 for(const h of corpus){
  const rows=pack(board(h));const result=check(rows,500000,h), jtimes=[],wtimes=[];
  for(let n=0;n<5;n++){let t=ct();let j=jSearch(rows,500000);jtimes.push(ct()-t);t=ct();let r=rSearch(rows,500000);wtimes.push(ct()-t);assert.deepEqual(j,r,h);}
  let jm=median(jtimes),wm=median(wtimes);console.log(JSON.stringify({board:h,jsMs:jm,wasmMs:wm,speedup:jm/wm,...result}));
 }
 for(const b of [
   Array(16).fill(0),
   [1,0,0,0,...Array(12).fill(0)],
   [1,2,3,4,...Array(12).fill(0)],
   [15,15,16,16,...Array(12).fill(0)],
   [17,16,15,14,13,12,11,10,9,8,7,6,5,4,3,2],
   [2,3,2,3,3,2,3,2,2,3,2,3,3,2,3,2],
   [1,2,3,4,0,5,6,7,0,8,9,10,0,11,12,13]
 ])for(const budget of [1,10,1000,10000])check(pack(b),budget,'edge '+b.join(','));
 const Game=require(path.resolve(__dirname,'../../2048-expectimax/expectimax2048.js'));
 const trace=crypto.createHash('sha256');
 for(const seed of [42,123,0xffffffff]){
   const rng=Game.createRng(seed);let b=Game.initialBoard(rng);let count=0;
   for(let i=0;i<300;i++){
     const r=check(pack(b.map(v=>v?Math.log2(v):0)),10000,'seed '+seed+' move '+i);
     if(r.dir===null)break;const d=['up','right','down','left'].indexOf(r.dir);
     const next=Game.move(b,d);assert(next.moved);b=Game.spawn(next.board,rng).board;
     trace.update(JSON.stringify([seed,i,r,b]));count++;
   }
   console.log('Matched seeded moves',seed,count);
 }
 console.log('Trace SHA-256',trace.digest('hex'));
 console.log('PASS: identical direction, depth, value, nodes, TT hits and forced status');
})().catch(e=>{console.error(e);process.exit(1)});
