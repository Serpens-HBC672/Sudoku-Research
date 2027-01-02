'use strict';
const fs=require('node:fs'),path=require('node:path'),zlib=require('node:zlib'),crypto=require('node:crypto'),assert=require('node:assert/strict'),{Worker}=require('node:worker_threads');
const html=fs.readFileSync(process.argv[2]||path.resolve(__dirname,'../../2048-Operation-65536-Plus.html'),'utf8');
const script=id=>html.match(new RegExp('<script type="text/plain" id="'+id+'">([\\s\\S]*?)<\\/script>'))[1];
const data=id=>Buffer.from(script(id).replace(/\s/g,''),'base64');
const raw=zlib.gunzipSync(data('egtbExtensionGzipB64'));
const meta=JSON.parse(html.match(/const EGTB_EXTENSION_META = (\{[^}]+\});/)[1]);
assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),meta.raw_sha256);
const n=raw.readUInt32LE(12);assert.equal(n,meta.records);assert.equal(raw.length,16+n*6);
const keys=new Uint32Array(raw.buffer,raw.byteOffset+16,n);
const ranks=[12,28,32,36,40,44,48,52,56,60];
function board(k){let h=0xfff0fffn;for(const sh of ranks){h|=BigInt(k%9)<<BigInt(sh);k=Math.floor(k/9);}assert.equal(k,0);return h.toString(16).padStart(16,'0');}
let source=script('egtbWorkerSrc');
source=source.replace('let core_ai_logic = null;','let core_ai_logic = null; let baselineCore;')
.replace('await createAICore({ wasmBinary: d.wasm }),d.rust,d.extension','(baselineCore=await createAICore({ wasmBinary: d.wasm })),d.rust,d.extension')
.replace("} else if(d.type === 'calculate'){",`} else if(d.type==='probe-extension'){
  const results=d.boards.map(h=>{
    const b=BigInt('0x'+h),old=Array.from(baselineCore.find_best_egtb_move(b,256)),next=Array.from(ai_core.find_best_egtb_move(b,256));
    const oldOther=Array.from(baselineCore.find_best_egtb_move(b,512)),newOther=Array.from(ai_core.find_best_egtb_move(b,512));
    return {h,old,next,other:JSON.stringify(oldOther)===JSON.stringify(newOther)};
  });__post({type:'probed',results});
} else if(d.type === 'calculate'){`);
assert(source.includes('baselineCore=await'));
const w=new Worker('const {parentPort}=require("worker_threads");globalThis.self={postMessage:m=>parentPort.postMessage(m)};'+source+'\nparentPort.on("message",data=>self.onmessage({data}));',{eval:true});
function ask(d){return new Promise((resolve,reject)=>{w.once('message',resolve);w.once('error',reject);w.postMessage(d)})}
(async()=>{try{
 const ready=await ask({type:'init',wasm:data('egtbWasmB64'),rust:data('rustEgtbWasmB64'),extension:raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength)});
 assert.equal(ready.type,'ready',JSON.stringify(ready));assert.equal(ready.extensionCount,n);
 const sample=Array.from({length:500},(_,i)=>board(keys[Math.floor(i*keys.length/500)]));
 const r=await ask({type:'probe-extension',boards:sample});assert.equal(r.type,'probed',JSON.stringify(r));
 let oldHits=0,newHits=0;const examples=[];
 for(const x of r.results){
  assert(x.other,'512 unchanged');if(x.old.some(v=>v>0)){oldHits++;assert.deepEqual(x.old,x.next,'old positive hit altered')}
  else if(x.next.some(v=>v>0)){newHits++;if(examples.length<3)examples.push(x)}
 }
 assert(newHits>0,'no real extension hits');console.log(JSON.stringify({records:n,probed:sample.length,oldHits,newHits,examples},null,2));
 // Repeat a full seeded EGTB decision on a masked sample only when valid, not compare old trace after genuine new table hit.
}finally{await w.terminate()}})().catch(e=>{console.error(e);process.exitCode=1});
