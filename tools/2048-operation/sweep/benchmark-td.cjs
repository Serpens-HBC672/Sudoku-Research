'use strict';
const fs=require('fs'),path=require('path'),assert=require('assert/strict'),crypto=require('crypto'),{performance}=require('perf_hooks'),C=require('./core.cjs'),{patchTD}=require('./td-hot.cjs');
const file=process.argv[2];assert(file);const bytes=fs.readFileSync(file);assert.equal(C.SHA(bytes),C.MODEL_SHA);assert.equal(bytes.byteOffset%4,0);
const src=C.readPage().td;
function model(src){
 new Function('self','module','exports','require',src)({},undefined,undefined,undefined);
 const N=globalThis.NTuple2048,spec=N.MODEL_CATALOG['8x6'],tables=spec.patterns.map((_,i)=>new Float32Array(bytes.buffer,bytes.byteOffset+i*16777216*4,16777216));
 return new N.NTupleSolver(new N.NTupleModel(tables,spec.patterns),{ply:2,target:65536,criticalSearch:true,criticalEmpty:1,criticalTile:8192});
}
const variants=[['original',src],['unrolled',patchTD(src,{cache:false,fastLoad:false,fastMoves:false})],['cache',patchTD(src,{unroll:false,fastLoad:false,fastMoves:false})],['both',patchTD(src,{fastLoad:false})]];
const all=variants.map(([name,s])=>({name,solver:model(s)}));
const boards=[];
for(const seed of [42,123,456,789]){
 const st=C.fresh(seed);
 for(let i=0;i<500&&!C.terminal(st.b);i++){
  const r=all[0].solver.chooseMove(st.b);boards.push([...st.b]);C.advance(st,r.direction);
 }
}
boards.push([8192,4096,2048,1024,512,256,128,64,32,16,8,4,2,4,8,0],[16384,8192,4096,2048,1024,512,256,128,64,32,16,4,2,2,4,0],[32768,32768,2,4,...Array(12).fill(0)]);
const clean=({elapsedMs,...x})=>x;
const ref=boards.map(b=>clean(all[0].solver.chooseMove(b)));
for(const x of all.slice(1))for(let i=0;i<boards.length;i++)assert.deepEqual(clean(x.solver.chooseMove(boards[i])),ref[i],x.name+' '+i);
const results=[];for(let j=0;j<3;j++)for(let i=0;i<all.length;i++){
 const x=all[(i+j)%all.length],t=performance.now();for(const b of boards)x.solver.chooseMove(b);results.push({name:x.name,round:j,ms:performance.now()-t})
}
console.log(JSON.stringify({boards:boards.length,runs:results},null,2));
const fresh=[];
for(const seed of [42,123,456,789]){
 let pair=[];
 for(const [name,source] of [['original',src],['both',patchTD(src,{fastLoad:false})]]){
  const solver=model(source),state=C.fresh(seed),start=performance.now(),moves=[];
  while(C.stage(state.b)==='td'&&!C.terminal(state.b)){
   const r=clean(solver.chooseMove(state.b));assert(Number.isInteger(r.direction));moves.push(r);C.advance(state,r.direction);
  }
  const result={seed,name,ms:performance.now()-start,steps:state.steps,score:state.score,maxTile:Math.max(...state.b),trace:C.SHA(JSON.stringify(moves)),board:state.b,moves:state.moves};
  pair.push(result);const {moves:unused,...small}=result;console.log(JSON.stringify(small));
 }
 const eq=({name,ms,...r})=>r;assert.deepEqual(eq(pair[0]),eq(pair[1]));fresh.push(pair);
}
console.log(JSON.stringify({freshTotalMs:{original:fresh.reduce((n,p)=>n+p[0].ms,0),optimized:fresh.reduce((n,p)=>n+p[1].ms,0)},steps:fresh.reduce((n,p)=>n+p[0].steps,0),fullTDPrefixParity:true}));
