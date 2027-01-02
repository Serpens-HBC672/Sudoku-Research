'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),C=require('./core.cjs');
function collect(base,inputs,page){
 const id=page.id,done=C.readLedger(base,id),partial=new Map(),before=done.size;
 function loadCP(dir){
  const d=path.join(dir,'checkpoints');if(!fs.existsSync(d))return;
  for(const f of fs.readdirSync(d).filter(f=>/^\d+\.json$/.test(f))){
   const c=JSON.parse(fs.readFileSync(path.join(d,f),'utf8'));assert.equal(f,c.seed+'.json');C.resume(c,id);
   if(done.has(c.seed))continue;
   if(partial.has(c.seed)){
    let old=partial.get(c.seed);const [small,big]=old.steps<=c.steps?[old,c]:[c,old];
    assert(big.moves.startsWith(small.moves),'diverging checkpoints '+c.seed);
    if(big.steps===small.steps)assert.deepEqual(big,small);
    partial.set(c.seed,big);
   }else partial.set(c.seed,c);
  }
 }
 loadCP(base);
 for(const dir of inputs){
  const manifest=JSON.parse(fs.readFileSync(path.join(dir,'manifest.json'),'utf8'));assert.equal(manifest.campaign,id);assert.deepEqual(manifest.configuration,page.metadata);
  for(const r of C.jsonl(path.join(dir,'delta.jsonl'))){C.validateRecord(r,id);if(done.has(r.seed))assert.deepEqual(done.get(r.seed),r,'conflicting result');else done.set(r.seed,r)}
  loadCP(dir);
 }
 for(const seed of partial.keys())if(done.has(seed))partial.delete(seed);
 const rows=[...done.values()].sort((a,b)=>a.seed-b.seed);
 C.atomic(path.join(base,'manifest.json'),JSON.stringify({campaign:id,configuration:page.metadata},null,2)+'\n');
 C.atomic(path.join(base,'completed.jsonl'),rows.map(r=>JSON.stringify(r)).join('\n')+(rows.length?'\n':''));
 const cd=path.join(base,'checkpoints');fs.mkdirSync(cd,{recursive:true});
 for(const [seed,c] of partial)C.atomic(path.join(cd,seed+'.json'),JSON.stringify(c)+'\n');
 for(const f of fs.readdirSync(cd).filter(f=>/^\d+\.json$/.test(f)))if(!partial.has(Number(f.slice(0,-5))))fs.unlinkSync(path.join(cd,f));
 const maxTileHistogram={};for(const r of rows)maxTileHistogram[r.maxTile]=(maxTileHistogram[r.maxTile]||0)+1;
 const best=rows.slice().sort((a,b)=>b.maxTile-a.maxTile||b.score-a.score||a.seed-b.seed).slice(0,20).map(({moves,...r})=>r);
 const summary={campaign:id,completed:done.size,newCompleted:done.size-before,partial:partial.size,maxTileHistogram,best};
 C.atomic(path.join(base,'summary.json'),JSON.stringify(summary,null,2)+'\n');
 console.log(JSON.stringify(summary));return summary;
}
if(require.main===module){
 const args=process.argv.slice(2),arg=(k,d)=>{let i=args.indexOf('--'+k);return i<0?d:args[i+1]};
 const page=C.readPage(),base=arg('base',path.join(__dirname,'results',page.id)),root=arg('artifacts','sweep-artifacts');
 const dirs=fs.existsSync(root)?fs.readdirSync(root).map(x=>path.join(root,x)).filter(x=>fs.existsSync(path.join(x,'manifest.json'))):[];
 const shardDirs=dirs.slice();
 for(const dir of shardDirs){const w=path.join(dir,"workers");if(fs.existsSync(w))for(const child of fs.readdirSync(w).map(x=>path.join(w,x)))if(fs.existsSync(path.join(child,"manifest.json")))dirs.push(child);}
 const planDir=arg('plan-dir',null);
 if(planDir){
  for(const dir of dirs){
   const shard=path.basename(path.dirname(dir))==='workers'?path.dirname(path.dirname(dir)):dir;
   const m=path.basename(shard).match(/^sweep-shard-(\d+)$/);assert(m,'unexpected artifact directory');
   const assigned=new Set(JSON.parse(fs.readFileSync(path.join(planDir,m[1]+'.json'),'utf8')));
   for(const r of C.jsonl(path.join(dir,'delta.jsonl')))assert(assigned.has(r.seed),'out-of-plan result');
   const cd=path.join(dir,'checkpoints');if(fs.existsSync(cd))for(const f of fs.readdirSync(cd).filter(f=>/^\d+\.json$/.test(f)))assert(assigned.has(Number(f.slice(0,-5))),'out-of-plan checkpoint');
  }
 }
 collect(base,dirs,page);
}
module.exports={collect};
