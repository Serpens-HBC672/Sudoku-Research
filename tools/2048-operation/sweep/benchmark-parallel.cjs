'use strict';
const assert=require('node:assert/strict'),{spawn}=require('node:child_process'),{performance}=require('node:perf_hooks'),C=require('./core.cjs'),{engines}=require('./run.cjs'),{partition}=require('./parallel.cjs');
const file=process.argv[2];assert(file);
async function child(seeds){
 const p=C.readPage(),start=performance.now(),e=await engines(p,file);const loaded=performance.now()-start,results=[];
 try{
  for(const seed of seeds){const s=C.fresh(seed);while(C.stage(s.b)==='td'&&!C.terminal(s.b)){const d=await e.choose(s.b,performance.now()+60000);C.advance(s,d);}
   results.push({seed,steps:s.steps,score:s.score,maxTile:Math.max(...s.b),trace:C.SHA(s.moves)})}
 }finally{await e.close()}
 console.log(JSON.stringify({loaded,elapsed:performance.now()-start,rss:process.resourceUsage().maxRSS,results}));
}
if(process.argv[3])child(JSON.parse(process.argv[3])).catch(e=>{console.error(e);process.exitCode=1});
else (async()=>{
 const seeds=[42,123,456,789],all=[];let ref;
 for(const n of [1,2,4]){
  const start=performance.now();
  const data=await Promise.all(partition(seeds,n).map(g=>new Promise((resolve,reject)=>{
   const p=spawn(process.execPath,[__filename,file,JSON.stringify(g)],{stdio:['ignore','pipe','inherit']});let out='';p.stdout.on('data',d=>out+=d);
   p.on('error',reject);p.on('exit',c=>c?reject(Error('child '+c)):resolve(JSON.parse(out)));
  })));
  const results=data.flatMap(x=>x.results).sort((a,b)=>a.seed-b.seed);if(ref)assert.deepEqual(results,ref);else ref=results;
  const row={processes:n,wallMs:performance.now()-start,steps:results.reduce((s,x)=>s+x.steps,0),rssMiBUpperBound:data.reduce((s,x)=>s+x.rss/1024,0),loadMs:data.map(x=>x.loaded),results};
  all.push(row);console.log(JSON.stringify(row));
 }
 console.log(JSON.stringify({speedup:all[0].wallMs/all[2].wallMs,allTraceParity:true}));
})().catch(e=>{console.error(e);process.exitCode=1});
