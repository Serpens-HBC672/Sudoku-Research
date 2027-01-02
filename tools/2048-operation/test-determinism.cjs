'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const crypto = require('node:crypto');
const { Worker } = require('node:worker_threads');
const Game = require('../2048-expectimax/expectimax2048.js');
const file = path.join(__dirname, '..', '2048-Operation-65536-Plus.html');
const html = fs.readFileSync(file, 'utf8');
const original = fs.readFileSync(path.join(__dirname,'..','drafting-games-1.single-2.html'));
const hash = value => crypto.createHash('sha256').update(value).digest('hex');
assert.equal(hash(original),'e94e6b509bdd870562ee907c2ae20653b205497f36bca5b2791e10132480fb71');

const scripts = [...html.matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)];
for(const m of scripts) if(!m[1].includes('text/plain') || m[1].includes('egtbWorkerSrc')) new vm.Script(m[2]);
const aiScript = scripts.find(m=>m[2].includes('function AI2048Kit(cfg)'))[2];
const rngSource = html.slice(html.indexOf('function createSeededRng(seed)'),html.indexOf('function nextRandom()'));
const rngFactory = vm.runInNewContext(rngSource+';createSeededRng');
for(const seed of [0,1,42,0x7fffffff,0xffffffff]){
  const a=rngFactory(seed),b=Game.createRng(seed);
  for(let i=0;i<1000;i++) assert.equal(a(),b(),'Mulberry32 mismatch');
}
const packed = board => Array.from({length:4},(_,r)=>board.slice(r*4,r*4+4).reduce((sum,v,c)=>sum|((v?Math.log2(v):0)<<(c*5)),0));
const unpack = rows => Array.from({length:16},(_,i)=>{const n=rows[i>>2]>>>((i&3)*5)&31;return n?2**n:0;});
function makeAI(clock){
  const c = {module:{exports:{}},performance:{now:clock}};
  vm.runInNewContext(aiScript,c);
  return c.module.exports();
}
function run(kit,seed,steps,forceSliced=false) {
  const rng=rngFactory(seed), trace=[];
  let board=Game.initialBoard(rng),score=0;
  trace.push([board,score]);
  for(let i=0;i<steps;i++){
    const rows=packed(board),opts={nodeBudget:10000};
    const m=forceSliced?kit.searchTask(rows,1,opts).step(0):kit.bestMove(rows,1,opts);
    if(m.dir===null) break;
    assert(m.nodes<=10000);
    const d=['up','right','down','left'].indexOf(m.dir),r=Game.move(board,d);
    assert(r.moved);
    assert.deepEqual(Array.from(unpack(kit._move(rows,['up','down','left','right'].indexOf(m.dir)))),r.board);
    let next=Game.spawn(r.board,rng);
    board=next.board;score+=r.score;
    trace.push([m.dir,m.depth,m.nodes,board,score,next.index,next.value]);
  }
  return trace;
}
let ticks=0;
const fast=makeAI(()=>0), slow=makeAI(()=>++ticks*123456);
for(const seed of [42,123]){
  const a=run(fast,seed,100), b=run(slow,seed,100,true);
  assert.deepEqual(JSON.parse(JSON.stringify(a)),JSON.parse(JSON.stringify(b)));
  console.log('heuristic',seed,a.length-1,hash(JSON.stringify(a)));
}
const high = [32768,32768,65536,65536,...Array(12).fill(0)];
assert.deepEqual(Array.from(unpack(fast._move(packed(high),2))),[65536,131072,0,0,...Array(12).fill(0)]);
console.log('5-bit high-rank merge verified');

const egtbSource = scripts.find(m=>m[1].includes('id="egtbWorkerSrc"'))[2];
const wasm=Buffer.from(scripts.find(m=>m[1].includes('id="egtbWasmB64"'))[2].replace(/\s/g,''),'base64');
assert.equal(wasm.length,2858453);
assert.equal(hash(wasm),'ab830751630f1bb1744087772942861d5379ea467fd930023530c91326c18140');
const rustWasm=Buffer.from(scripts.find(m=>m[1].includes('id="rustEgtbWasmB64"'))[2].replace(/\s/g,''),'base64');
function startWorker(rate) {
  const worker = new Worker(`
    const {parentPort,workerData}=require('node:worker_threads');
    globalThis.self={postMessage:m=>parentPort.postMessage(m)};
    let t=0; Object.defineProperty(globalThis,'performance',{configurable:true,value:{now:()=>++t*workerData.rate}});
    ${egtbSource}
    parentPort.on('message',data=>self.onmessage({data}));
  `,{eval:true,workerData:{rate}});
  let request;
  worker.on('message',m=>{if(request){const r=request;request=null;r.resolve(m);}});
  worker.on('error',e=>{if(request){const r=request;request=null;r.reject(e);}});
  function ask(data){return new Promise((resolve,reject)=>{request={resolve,reject};worker.postMessage(data);});}
  return {worker,ask};
}
(async()=>{
  const workers=[startWorker(1),startWorker(1000)];
  try {
    const init=await Promise.all(workers.map(w=>w.ask({type:'init',wasm,rust:rustWasm})));
    assert(init.every(x=>x.type==='ready'),JSON.stringify(init));
    const boards=['1000000000000001','1234000010000010','0000234501262367','f000123402343456','fedcba9876541100','fedcba0098765432','eeddcba987654300'];
    for(const board_encoded of boards){
      const inputs={type:'calculate',id:1,board_encoded,deterministic:true};
      const [a,b]=await Promise.all(workers.map(w=>w.ask(inputs)));
      assert.equal(a.type,'move_result',JSON.stringify(a));assert.equal(b.type,'move_result',JSON.stringify(b));
      const pick=({best_move,depth,source,logicalTicks})=>({best_move,depth,source,logicalTicks});
      assert.deepEqual(pick(a),pick(b));
      assert(a.best_move>=1&&a.best_move<=4);
      console.log('egtb',board_encoded,JSON.stringify(pick(a)));
    }
  } finally {await Promise.all(workers.map(w=>w.worker.terminate()));}
  // Run the exact embedded TD Worker with the real pinned 512 MiB model when supplied.
  const tdScript = scripts.find(m=>m[2].startsWith('window.__NTUPLE_WORKER_SOURCE__'))[2];
  const oldScript = [...original.toString().matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)].find(m=>m[2].startsWith('window.__NTUPLE_WORKER_SOURCE__'))[2];
  assert.equal(tdScript, oldScript, 'TD Worker must be byte-identical');
  if(process.argv[2]){
    const c={window:{},self:{postMessage:m=>{c.last=m;}},Blob,performance:{now:()=>++clock}};
    let clock=0;
    vm.createContext(c);
    vm.runInContext(tdScript,c);vm.runInContext(c.window.__NTUPLE_WORKER_SOURCE__,c);
    const file=await fs.openAsBlob(process.argv[2]);
    await c.self.onmessage({data:{type:'load',id:1,file}});
    assert.equal(c.last.type,'ready',JSON.stringify(c.last));
    const cases=[
      [2,4,8,16,0,0,2,4,0,0,0,0,0,0,0,0],
      [8192,4096,2048,1024,512,256,128,64,32,16,8,4,2,4,8,0],
      [32768,32768,2,4,...Array(12).fill(0)]
    ];
    for(const board of cases){
      c.performance.now=()=>++clock;
      await c.self.onmessage({data:{type:'move',id:2,board}});
      assert.equal(c.last.type,'move',JSON.stringify(c.last));
      const {elapsedMs,...a}=c.last.result;
      c.performance.now=()=>clock+=1000000;
      await c.self.onmessage({data:{type:'move',id:3,board}});
      assert.equal(c.last.type,'move',JSON.stringify(c.last));
      const {elapsedMs:unused,...b}=c.last.result;
      assert.equal(JSON.stringify(a),JSON.stringify(b));
      console.log('td',Math.max(...board),JSON.stringify(a));
    }
  }else console.log('TD source verified byte-identical; real weight test skipped (pass model path).');
  console.log('All deterministic core tests passed');
})().catch(e=>{console.error(e);process.exitCode=1;});
