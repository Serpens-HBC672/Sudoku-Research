'use strict';
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),assert=require('node:assert/strict'),{spawn}=require('node:child_process'),{performance}=require('node:perf_hooks');
const C=require('./core.cjs'),{collect}=require('./collect.cjs');
function partition(seeds,n){
 assert(Number.isInteger(n)&&n>=1&&n<=4);
 assert(new Set(seeds).size===seeds.length&&seeds.every(C.seedValid));
 const groups=Array.from({length:Math.min(seeds.length,n)},()=>[]);
 seeds.forEach((s,i)=>groups[i%groups.length].push(s));return groups;
}
async function main(){
 const args=process.argv.slice(2),arg=(k,d)=>{let i=args.indexOf('--'+k);return i<0?d:args[i+1]};
 const page=C.readPage(),seeds=JSON.parse(fs.readFileSync(arg('plan'),'utf8')),base=arg('base',path.join(__dirname,'results',page.id)),out=arg('out','sweep-delta');
 const model=arg('model',process.env.OPERATION_MODEL);assert(model);
 const n=Number(arg('processes',4));assert(Number.isInteger(n)&&n>=1&&n<=4);
 const groups=partition(seeds,Math.min(n,os.availableParallelism()));
 C.atomic(path.join(out,'manifest.json'),JSON.stringify({campaign:page.id,configuration:page.metadata},null,2)+'\n');
 console.log(JSON.stringify({parallel:groups.length,assigned:seeds.length,counts:groups.map(g=>g.length),cpu:os.availableParallelism()}));
 const start=performance.now(),workers=path.join(out,'workers');fs.mkdirSync(workers,{recursive:true});
 const dirs=groups.map((g,i)=>{let dir=path.join(workers,String(i));fs.mkdirSync(dir,{recursive:true});C.atomic(path.join(dir,'plan.json'),JSON.stringify(g)+'\n');return dir});
 const codes=await Promise.all(dirs.map(dir=>new Promise(resolve=>{
  const argv=[path.join(__dirname,'run.cjs'),'--plan',path.join(dir,'plan.json'),'--model',model,'--base',base,'--out',dir,'--budget-seconds',arg('budget-seconds','3000')];
  if(args.includes('--test-stop-after-moves'))argv.push('--test-stop-after-moves',arg('test-stop-after-moves'));
  const child=spawn(process.execPath,argv,{stdio:'inherit'});child.on('error',e=>{console.error(e);resolve(1)});child.on('exit',code=>resolve(code??1));
 })));
 const inputs=[out,...dirs.filter(d=>fs.existsSync(path.join(d,'manifest.json')))];
 const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'sweep-merge-'));
 try{
  collect(tmp,inputs,page);
  C.atomic(path.join(out,'delta.jsonl'),fs.readFileSync(path.join(tmp,'completed.jsonl')));
  const cp=path.join(out,'checkpoints');fs.mkdirSync(cp,{recursive:true});const next=path.join(tmp,'checkpoints');
  for(const f of fs.readdirSync(next))C.atomic(path.join(cp,f),fs.readFileSync(path.join(next,f)));
  for(const f of fs.readdirSync(cp).filter(f=>/^\d+\.json$/.test(f)))if(!fs.existsSync(path.join(next,f)))fs.unlinkSync(path.join(cp,f));
  // Only remove child data after the merged root is complete. Collector can
  // also recover child directories if the parent is interrupted.
  for(const d of dirs)fs.rmSync(d,{recursive:true,force:true});
 }finally{fs.rmSync(tmp,{recursive:true,force:true})}
 console.log(JSON.stringify({parallelWallMs:performance.now()-start,workerExitCodes:codes}));
 if(codes.some(x=>x!==0))process.exitCode=1;
}
if(require.main===module)main().catch(e=>{console.error(e);process.exitCode=1});
module.exports={partition};
