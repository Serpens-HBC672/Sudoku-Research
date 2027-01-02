'use strict';
const fs=require('node:fs'),path=require('node:path'),zlib=require('node:zlib'),assert=require('node:assert/strict'),{Worker}=require('node:worker_threads'),{performance}=require('node:perf_hooks');
const C=require('./core.cjs');
const {patchTD}=require('./td-hot.cjs');
const args=process.argv.slice(2);
const arg=(k,d)=>{const i=args.indexOf('--'+k);return i<0?d:args[i+1]};
function integer(k,d,min,max){const n=Number(arg(k,d));assert(Number.isInteger(n)&&n>=min&&n<=max,k);return n}
function startWorker(src,kind){
 const prefix=`const {parentPort}=require('node:worker_threads');const fs=require('node:fs'),crypto=require('node:crypto');globalThis.self={postMessage:m=>parentPort.postMessage(m)};globalThis.__operationLoadModel=(file,size,hash)=>{const b=fs.readFileSync(file);if(b.length!==size||b.byteOffset%4||crypto.createHash('sha256').update(b).digest('hex')!==hash)throw Error('pinned model verification failed');return b};\n`;
 const body=kind==='td'? `new Function('self','module','exports','require',${JSON.stringify(src)})(self,undefined,undefined,undefined);\n` : src+'\n';
 const suffix=`parentPort.on("message",async data=>{await self.onmessage({data});});`;
 const w=new Worker(prefix+body+suffix,{eval:true});let id=0,pending=null,dead=false;
 w.on('message',m=>{if(!pending||m.type==='progress')return;if(m.id!==undefined&&m.id!==pending.id)return;
  const p=pending;pending=null;clearTimeout(p.timer);if(m.type==='error')p.reject(Error(m.message));else p.resolve(m);
 });
 w.on('error',e=>{dead=true;if(pending){const p=pending;pending=null;clearTimeout(p.timer);p.reject(e)}});
 w.on('exit',code=>{dead=true;if(pending){const p=pending;pending=null;clearTimeout(p.timer);p.reject(Error('worker exit '+code))}});
 return {ask(data,ms=300000){return new Promise((resolve,reject)=>{
  assert(!dead&&!pending,'worker unavailable');const k=++id;
  const timer=setTimeout(()=>{pending=null;dead=true;w.terminate();reject(Error('engine deadline'))},Math.max(1,ms));
  pending={id:k,resolve,reject,timer};w.postMessage({...data,id:k});
 })},async close(){if(!dead){dead=true;await w.terminate()}}};
}
async function engines(page,model){
 let td,eg,heur;
 try{
 td=startWorker(patchTD(page.td),'td');const ready=await td.ask({type:'load',modelPath:path.resolve(model)},600000);
 assert.equal(ready.type,'ready');assert.equal(ready.sha256,C.MODEL_SHA);
 return {async choose(board,deadline){
  const stage=C.stage(board),ms=Math.min(300000,Math.max(1,deadline-performance.now()));
  if(stage==='td'){
   const r=await td.ask({type:'move',board},ms);assert.equal(r.type,'move');assert(!r.result.handoff);assert(Number.isInteger(r.result.direction));return r.result.direction;
  }
  if(stage==='egtb'){
   if(!eg){eg=startWorker(page.script('egtbWorkerSrc'),'egtb');
    const raw=zlib.gunzipSync(page.data('egtbExtensionGzipB64'));
    assert.equal(C.SHA(raw),'8b1d2039235ef145cc0c8e8e7a7dae45a23e4dc81ecac6916c29b52e30e53249');
    const ready=await eg.ask({type:'init',wasm:page.data('egtbWasmB64'),rust:page.data('rustEgtbWasmB64'),extension:raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength)},ms);
    assert.equal(ready.type,'ready');assert.equal(ready.extensionCount,5124646);
   }
   const r=await eg.ask({type:'calculate',board_encoded:board.map(x=>C.rank(x).toString(16)).join(''),deterministic:true},ms);
   assert.equal(r.type,'move_result');assert(r.best_move>=1&&r.best_move<=4);return [-1,3,1,0,2][r.best_move];
  }
  if(!heur){
   let wasm=page.data('rustHeuristicWasmB64').toString('base64');
   const src=`const w=new WebAssembly.Instance(new WebAssembly.Module(Buffer.from("${wasm}","base64")),{}).exports;w.init();self.onmessage=({data})=>{try{const rows=data.rows,d=w.search_adaptive(...rows);self.postMessage({type:'decision',id:data.id,d,depth:w.result_depth(),nodes:w.result_nodes()})}catch(e){self.postMessage({type:'error',id:data.id,message:String(e)})}};`;
   heur=startWorker(src,'wasm');
  }
  const rows=[0,1,2,3].map(i=>board.slice(i*4,i*4+4).reduce((s,v,j)=>s|(C.rank(v)<<(j*5)),0));
  const r=await heur.ask({type:'move',rows},ms);assert.equal(r.type,'decision');assert(r.d>=0&&r.d<4);return [0,2,3,1][r.d];
 },async close(){await Promise.all([td,eg,heur].filter(Boolean).map(x=>x.close()))}};
 }catch(e){await Promise.all([td,eg,heur].filter(Boolean).map(x=>x.close()));throw e}
}
async function main(){
 const page=C.readPage();const model=arg('model',process.env.OPERATION_MODEL);
 if(args.includes('--identify')){console.log(JSON.stringify({campaign:page.id,configuration:page.metadata}));return}
 assert(model,'--model required');const base=arg('base',path.join(__dirname,'results',page.id));
 const out=arg('out',base);fs.mkdirSync(out,{recursive:true});
 const seeds=JSON.parse(fs.readFileSync(arg('plan'),'utf8'));assert(Array.isArray(seeds)&&new Set(seeds).size===seeds.length&&seeds.every(C.seedValid));
 const budget=integer('budget-seconds',3000,1,18000),cap=integer('test-stop-after-moves',0,0,1000000);
 const done=C.readLedger(base,page.id);for(const r of C.jsonl(path.join(out,'delta.jsonl'))){C.validateRecord(r,page.id);if(done.has(r.seed))assert.deepEqual(done.get(r.seed),r);done.set(r.seed,r)}
 C.atomic(path.join(out,'manifest.json'),JSON.stringify({campaign:page.id,configuration:page.metadata},null,2)+'\n');
 const pending=seeds.filter(s=>!done.has(s));console.log(JSON.stringify({campaign:page.id,planned:seeds.length,skipped:seeds.length-pending.length}));
 if(!pending.length)return;
 const backend=await engines(page,model);const deadline=performance.now()+budget*1000;
 try{
  for(const seed of pending){
   if(performance.now()>=deadline)break;
   const local=C.readCheckpoint(out,seed,page.id),prior=C.readCheckpoint(base,seed,page.id);
   if(local&&prior){const [small,big]=local.steps<=prior.steps?[local,prior]:[prior,local];assert(big.moves.startsWith(small.moves),'diverging prior checkpoints')}
   let s=local&&prior?(local.steps>=prior.steps?local:prior):local||prior||C.fresh(seed);
   const file=path.join(out,'checkpoints',seed+'.json');
   const save=()=>C.atomic(file,JSON.stringify(C.checkpoint(s,page.id))+'\n');
   console.log(JSON.stringify({seed,resumeStep:s.steps,stage:C.stage(s.b)}));
   while(!C.terminal(s.b)){
    if(performance.now()>=deadline||(cap&&s.steps>=cap)){save();break}
    let d;try{d=await backend.choose(s.b,deadline)}catch(e){save();if(performance.now()>=deadline)break;throw e}
    if(performance.now()>=deadline){save();break}
    const prev=C.stage(s.b);C.advance(s,d);
    if(s.steps%256===0||C.stage(s.b)!==prev){save();console.log(JSON.stringify({seed,steps:s.steps,maxTile:Math.max(...s.b),stage:C.stage(s.b),score:s.score}))}
   }
   if(C.terminal(s.b)){
    const r=C.record(s,page.id);fs.appendFileSync(path.join(out,'delta.jsonl'),JSON.stringify(r)+'\n');if(fs.existsSync(file))fs.unlinkSync(file);
    console.log(JSON.stringify({complete:seed,score:r.score,steps:r.steps,maxTile:r.maxTile}));continue;
   }
   // A partial run is not a losing seed. Stop this tranche, retain the exact checkpoint.
   break;
  }
 }finally{await backend.close()}
}
if(require.main===module)main().catch(e=>{console.error(e);process.exitCode=1});
module.exports={engines};
