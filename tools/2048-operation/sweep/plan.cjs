'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),C=require('./core.cjs');
function allocate(done,start,end,count,shards){
 assert(C.seedValid(start)&&C.seedValid(end)&&start<=end);
 assert(Number.isInteger(count)&&count>=1&&count<=100000&&Number.isInteger(shards)&&shards>=1&&shards<=20);
 const seeds=[];for(let seed=start;seed<=end&&seeds.length<count;seed++)if(!done.has(seed))seeds.push(seed);
 const jobs=Array.from({length:Math.min(shards,seeds.length)},()=>[]);seeds.forEach((seed,i)=>jobs[i%jobs.length].push(seed));
 return jobs;
}
if(require.main===module){
 const args=process.argv.slice(2),arg=(k,d)=>{let i=args.indexOf('--'+k);return i<0?d:args[i+1]};
 const page=C.readPage(),base=arg('base',path.join(__dirname,'results',page.id)),out=arg('out','plans');
 const jobs=allocate(C.readLedger(base,page.id),Number(arg('start',0)),Number(arg('end',C.MAX_SEED)),Number(arg('count',200)),Number(arg('shards',20)));
 fs.mkdirSync(out,{recursive:true});jobs.forEach((a,i)=>C.atomic(path.join(out,i+'.json'),JSON.stringify(a)+'\n'));
 C.atomic(path.join(out,'manifest.json'),JSON.stringify({campaign:page.id,configuration:page.metadata},null,2)+'\n');
 const matrix={include:jobs.map((_,i)=>({shard:i}))},count=jobs.flat().length;
 console.log(JSON.stringify({campaign:page.id,count,matrix,first:jobs[0]?.[0]??null,last:Math.max(-1,...jobs.map(a=>a.at(-1)??-1))}));
 if(process.env.GITHUB_OUTPUT)fs.appendFileSync(process.env.GITHUB_OUTPUT,`campaign=${page.id}\ncount=${count}\nmatrix=${JSON.stringify(matrix.include.length?matrix:{include:[{shard:0}]})}\n`);
}
module.exports={allocate};
