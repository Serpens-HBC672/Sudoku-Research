const fs=require('fs'),{Worker}=require('worker_threads'),assert=require('assert'),path=require('path');
const html=fs.readFileSync(process.env.OP_EGTB_BASELINE_HTML || path.join(__dirname,'../../2048-Operation-65536-Plus.html'),'utf8');
let orig=html.match(/<script type="text\/plain" id="egtbWorkerSrc">([\s\S]*?)<\/script>/)[1];
orig=orig.replace(/\/\* RUST_EGTB_ADAPTER_BEGIN \*\/[\s\S]*?\/\* RUST_EGTB_ADAPTER_END \*\//,'').replace(/if\(!d\.rust\)throw new Error\("Rust残局搜索 WASM 缺失"\);\s*/,'').replace(/ai_core = await installRustEgtb\(await createAICore\(\{ wasmBinary: d\.wasm \}\),\s*d\.rust\);/,'ai_core = await createAICore({ wasmBinary: d.wasm });');
assert(orig.includes('ai_core = await createAICore({ wasmBinary: d.wasm });'),'Provide pinned phase-one HTML with OP_EGTB_BASELINE_HTML');
const bytes=Buffer.from(html.match(/<script type="text\/plain" id="egtbWasmB64">([\s\S]*?)<\/script>/)[1].replace(/\s/g,''),'base64');
const wasm=fs.readFileSync(process.env.OP_EGTB_RUST_WASM || path.join(__dirname,'target/wasm32-unknown-unknown/release/operation_egtb.wasm'));
assert.equal(require('crypto').createHash('sha256').update(bytes).digest('hex'),'ab830751630f1bb1744087772942861d5379ea467fd930023530c91326c18140');
const adapter=fs.readFileSync(path.join(__dirname,'adapter.js'),'utf8');
function build(rust) {
 let src=orig.replace('let operationDeterministic = false','let attempts=[];let operationDeterministic = false')
 .replace('finally {operationTicks = Math.max(operationTicks, before + 1); operationClockWarmup = 0;}','finally {operationTicks = Math.max(operationTicks, before + 1); operationClockWarmup = 0;attempts.push({depth,timeout,nodes:String(player.node),stopped:player.stop_search,best:player.best_operation,scores:player.scores,ticks:operationTicks});}')
 .replace('const t0 = performance.now();','attempts=[];const t0 = performance.now();')
 .replace('source: core_ai_logic.last_move, logicalTicks:','source: core_ai_logic.last_move, attempts, logicalTicks:');
 if(rust) src=src.replace('ai_core = await createAICore({ wasmBinary: d.wasm });','ai_core = await installRustEgtb(await createAICore({ wasmBinary: d.wasm }), d.rust);')+adapter;
 const w=new Worker('const {parentPort}=require("worker_threads");globalThis.self={postMessage:m=>parentPort.postMessage(m)};'+src+'\nparentPort.on("message",data=>self.onmessage({data}));',{eval:true});
 return {w,ask(data){return new Promise((resolve,reject)=>{const done=x=>{w.off('error',fail);resolve(x)};const fail=e=>{w.off('message',done);reject(e)};w.once('message',done);w.once('error',fail);w.postMessage(data)})}}
}
(async()=>{const a=build(false),b=build(true);try{
 await a.ask({type:'init',wasm:bytes});await b.ask({type:'init',wasm:bytes,rust:wasm});
 let fixtures=['1000000000000001','1234000010000010','0000234501262367','f000123402343456','fedcba9876541100','fedcba0098765432','eeddcba987654300','112010056abc0def','522400407abc0def','486280428abc0def'];
 let seed=12345;for(let i=0;i<12;i++){let st='';for(let j=0;j<16;j++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;st+=(j<2?'0':((seed>>>16)%(5+i%5)).toString(16));}fixtures.push(st);}
 if(process.env.OP_EGTB_FIXTURES)fixtures=process.env.OP_EGTB_FIXTURES.split(',');
 for(const [i,h] of fixtures.entries()){const d={type:'calculate',id:i+1,board_encoded:h,deterministic:true};let x,y;if(i%2===0){x=await a.ask(d);y=await b.ask(d)}else{y=await b.ask(d);x=await a.ask(d)}
 console.log(JSON.stringify({h,cpp:{...x,attempts:x.attempts?.length},rust:{...y,attempts:y.attempts?.length},attemptSha256:require('crypto').createHash('sha256').update(JSON.stringify(x.attempts)).digest('hex'),parity:JSON.stringify(x.attempts)===JSON.stringify(y.attempts)}));
 try{assert.deepStrictEqual(x.attempts,y.attempts);assert.equal(x.best_move,y.best_move);assert.equal(x.depth,y.depth);assert.equal(x.logicalTicks,y.logicalTicks);assert.equal(x.source,y.source);}catch(err){console.log(JSON.stringify({cppAttempts:x.attempts,rustAttempts:y.attempts}));throw err;}
 }
 }finally{await a.w.terminate();await b.w.terminate()}})().catch(e=>{console.error(e);process.exitCode=1});
