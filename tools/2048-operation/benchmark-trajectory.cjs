'use strict';
// Matched trajectory, not two independently diverging game paths. Excludes startup.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto'),os=require('node:os'),{performance}=require('node:perf_hooks');
const html=fs.readFileSync(process.env.OPERATION_HTML||path.join(__dirname,'..','2048-Operation-65536-Plus.html'),'utf8');
const jsCode=[...html.matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)].find(m=>m[2].includes('function AI2048Kit(cfg)'))[2];
const m={exports:{}};new Function('module','performance',jsCode)(m,performance);
const raw=Buffer.from(html.match(/<script type="text\/plain" id="rustHeuristicWasmB64">([\s\S]*?)<\/script>/)[1].replace(/\s/g,''),'base64');
const Game=require('../2048-expectimax/expectimax2048.js');
const dirs=['up','down','left','right'],pack=b=>Array.from({length:4},(_,r)=>b.slice(r*4,r*4+4).reduce((n,v,c)=>n|((v?Math.log2(v):0)<<(c*5)),0));
const med=a=>a.slice().sort((a,b)=>a-b)[Math.floor(a.length/2)],sum=a=>a.reduce((a,b)=>a+b,0);
const hash=crypto.createHash('sha256');
(async()=>{
  const js=m.exports(),w=new WebAssembly.Instance(new WebAssembly.Module(raw),{}).exports;assert.equal(w.init(),1);
  const budget=500000,seed=42,rng=Game.createRng(seed);let board=Game.initialBoard(rng),score=0,steps=0,nodes=0;
  const times={js:[],rust:[]};
  function runJ(rows){let t=performance.now(),r=js.bestMove(rows,1,{nodeBudget:budget});times.js.push(performance.now()-t);return {dir:r.dir,depth:r.depth,nodes:r.nodes,value:r.value,ttHits:r.ttHits||0,forced:!!r.forced};}
  function runW(rows){let t=performance.now(),d=w.search(...rows,budget);const r={dir:d<0?null:dirs[d],depth:w.result_depth(),nodes:w.result_nodes(),value:w.result_value(),ttHits:w.result_tt_hits(),forced:!!w.result_forced()};times.rust.push(performance.now()-t);return r}
  // Warm both paths without including initialization.
  for(let i=0;i<5;i++){runJ(pack(board));runW(pack(board));}times.js.length=times.rust.length=0;
  for(let i=0;i<100;i++){
    const rows=pack(board);let j,r;if(i%2){r=runW(rows);j=runJ(rows)}else{j=runJ(rows);r=runW(rows)}assert.deepEqual(j,r);
    if(!j.dir)break;const d=['up','right','down','left'].indexOf(j.dir),next=Game.move(board,d);assert(next.moved);
    board=Game.spawn(next.board,rng).board;score+=next.score;steps++;nodes+=j.nodes;hash.update(JSON.stringify([j,board,score]));
  }
  console.log(JSON.stringify({cpu:os.cpus()[0]?.model,node:process.version,steps,seed,budget,nodes,score,maxTile:Math.max(...board),jsTotalMs:sum(times.js),rustTotalMs:sum(times.rust),jsMedianMs:med(times.js),rustMedianMs:med(times.rust),speedup:sum(times.js)/sum(times.rust),traceSha256:hash.digest('hex')},null,2));
})().catch(e=>{console.error(e);process.exit(1)});
