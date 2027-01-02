'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),{spawnSync}=require('node:child_process');
const C=require('./core.cjs'),{engines}=require('./run.cjs'),{allocate}=require('./plan.cjs'),{collect}=require('./collect.cjs');
const root=fs.mkdtempSync(path.join(os.tmpdir(),'2048-sweep-test-'));
const page=C.readPage(),model=process.argv[2]||process.env.OPERATION_MODEL;
assert(model,'pass pinned real 8x6patt.f32 model');
assert.deepEqual(allocate(new Map([[0,{}],[2,{}]]),0,6,4,2),[[1,4],[3,5]]);
assert.deepEqual(allocate(new Map([[4294967294,{}]]),4294967294,4294967295,4,2),[[4294967295]]);
assert.equal(C.stage([32768,...Array(15).fill(0)]),'egtb');assert.equal(C.stage([32768,32768,...Array(14).fill(0)]),'adaptive');assert.equal(C.stage([65536,...Array(15).fill(0)]),'adaptive');
const plan=path.join(root,'plan.json');C.atomic(plan,'[42]\n');
const run=(base,out,cap)=>{
 const r=spawnSync(process.execPath,[path.join(__dirname,'run.cjs'),'--plan',plan,'--model',model,'--base',base,'--out',out,'--budget-seconds','120','--test-stop-after-moves',String(cap)],{stdio:'inherit'});
 assert.equal(r.status,0);
};
(async()=>{
 try{
 const base=path.join(root,'ledger'),p1=path.join(root,'part1'),p2=path.join(root,'part2'),direct=path.join(root,'direct');
 run(base,p1,100);collect(base,[p1],page);assert.equal(C.readCheckpoint(base,42,page.id).steps,100);
 run(base,p2,200);collect(base,[p2],page);run(path.join(root,'empty'),direct,200);
 assert.deepEqual(JSON.parse(fs.readFileSync(path.join(base,'checkpoints/42.json'),'utf8')),JSON.parse(fs.readFileSync(path.join(direct,'checkpoints/42.json'),'utf8')));
 console.log('Actual model 100+100 resumed == uninterrupted 200');
 const e=await engines(page,model);try{
  for(const b of [C.fresh(42).b,[...'000105334fcb3a98'].map(c=>c==='0'?0:2**parseInt(c,16)),[32768,32768,...Array(14).fill(0)],[65536,...Array(15).fill(0)]]){
   const d=await e.choose(b,performance.now()+60000);assert(C.Game.move(b,d).moved);console.log('Three-stage routing',C.stage(b),d,Math.max(...b));
  }
 }finally{await e.close()}
 // Generate an independently legal, fully completed low-tile game to exercise
 // ledger validation/skip/idempotence, without claiming it is a solver result.
 let sample=C.fresh(123);while(!C.terminal(sample.b)){const d=[0,1,2,3].find(d=>C.Game.move(sample.b,d).moved);C.advance(sample,d)}
 const r=C.record(sample,page.id),fake=path.join(root,'ledger-fixture');C.atomic(path.join(fake,'manifest.json'),JSON.stringify({campaign:page.id,configuration:page.metadata}));C.atomic(path.join(fake,'delta.jsonl'),JSON.stringify(r)+'\n');
 const s=collect(base,[fake],page);assert.equal(s.completed,1);assert.equal(collect(base,[fake],page).newCompleted,0);
 assert(!allocate(C.readLedger(base,page.id),123,124,2,1).flat().includes(123));
 console.log('Checkpoint merge, terminal accounting, duplicate skip, uint32 boundary PASS');
 }finally{fs.rmSync(root,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1});
