'use strict';
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),assert=require('node:assert/strict'),{spawnSync}=require('node:child_process');
const C=require('./core.cjs'),{partition}=require('./parallel.cjs'),{allocate}=require('./plan.cjs'),{collect}=require('./collect.cjs');
const model=process.argv[2];assert(model);
const groups=allocate(new Map([[17,{}]]),0,999,200,20).flatMap(g=>partition(g,4)),unique=groups.flat();
assert.equal(groups.length,80);assert.equal(unique.length,200);assert.equal(new Set(unique).size,200);assert(!unique.includes(17));
const root=fs.mkdtempSync(path.join(os.tmpdir(),'sweep-parallel-test-')),page=C.readPage(),base=path.join(root,'ledger'),seeds=[42,123,456,789].slice(0,Math.min(4,os.availableParallelism())),plan=path.join(root,'plan.json');
C.atomic(plan,JSON.stringify(seeds));
function run(out,cap){const r=spawnSync(process.execPath,[path.join(__dirname,'parallel.cjs'),'--plan',plan,'--model',model,'--out',out,'--base',base,'--processes','4','--budget-seconds','120','--test-stop-after-moves',String(cap)],{stdio:'inherit'});assert.equal(r.status,0);collect(base,[out],page)}
try{
 run(path.join(root,'first'),100);for(const seed of seeds)assert.equal(C.readCheckpoint(base,seed,page.id).steps,100);
 run(path.join(root,'second'),200);for(const seed of seeds)assert.equal(C.readCheckpoint(base,seed,page.id).steps,200);
 console.log('80 disjoint groups; real-model 4-process checkpoint/resume and merge PASS');
}finally{fs.rmSync(root,{recursive:true,force:true})}
