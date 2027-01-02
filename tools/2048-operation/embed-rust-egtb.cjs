'use strict';
// Preserve the pinned upstream small tables and scheduler; replace its AIPlayer search with Rust/WASM.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const wasmPath=process.argv[2];
if(!wasmPath)throw Error('Specify compiled EGTB Rust .wasm');
const file=process.argv[3]||path.join(__dirname,'..','2048-Operation-65536-Plus.html');
const binary=fs.readFileSync(wasmPath),adapter=fs.readFileSync(path.join(__dirname,'rust-egtb','adapter.js'),'utf8');
const module_=new WebAssembly.Module(binary);
const exports_=new Set(WebAssembly.Module.exports(module_).map(x=>x.name));
for(const name of ['egtb_init','egtb_board','egtb_prune','egtb_do_check','egtb_stop','egtb_clear','egtb_start','egtb_best','egtb_score','egtb_stopped','egtb_nodes','egtb_dead','egtb_evaluate','egtb_move'])if(!exports_.has(name))throw Error('Missing '+name);
let html=fs.readFileSync(file,'utf8');
const sha=crypto.createHash('sha256').update(binary).digest('hex');
const payload='<script type="text/plain" id="rustEgtbWasmB64">\n'+binary.toString('base64').match(/.{1,120}/g).join('\n')+'\n</script>';
const tag=/<script type="text\/plain" id="rustEgtbWasmB64">[\s\S]*?<\/script>/;
const replace=(old,newText)=>{
  if(!html.includes(old))throw Error('Expected page anchor missing '+old.slice(0,100));
  html=html.replace(old,()=>newText);
};
if(tag.test(html)){
  html=html.replace(tag,()=>payload);
  html=html.replace(/const RUST_EGTB_SHA256 = '[a-f0-9]{64}';/,()=> "const RUST_EGTB_SHA256 = '"+sha+"';");
  html=html.replace(/\/\* RUST_EGTB_ADAPTER_BEGIN \*\/[\s\S]*?\/\* RUST_EGTB_ADAPTER_END \*\//,()=> '/* RUST_EGTB_ADAPTER_BEGIN */\n'+adapter+'\n/* RUST_EGTB_ADAPTER_END */');
}else{
  replace("const WASM_SHA256 = 'ab830751630f1bb1744087772942861d5379ea467fd930023530c91326c18140';",
    "const WASM_SHA256 = 'ab830751630f1bb1744087772942861d5379ea467fd930023530c91326c18140';\n  const RUST_EGTB_SHA256 = '"+sha+"';");
  replace("const wasmEl = document.getElementById('egtbWasmB64'), srcEl = document.getElementById('egtbWorkerSrc');",
    "const wasmEl = document.getElementById('egtbWasmB64'), srcEl = document.getElementById('egtbWorkerSrc'), rustEl = document.getElementById('rustEgtbWasmB64');");
  replace('if(!wasmEl || !srcEl){','if(!wasmEl || !srcEl || !rustEl){');
  replace("          set({ progress:0.35, message:'正在启动后台线程并初始化 WASM（声明初始内存 256 MiB）…' });",
`          const rustBin=atob(rustEl.textContent.replace(/\\s+/g,''));
          const rustBytes=new Uint8Array(rustBin.length);
          for(let i=0;i<rustBin.length;i++)rustBytes[i]=rustBin.charCodeAt(i);
          if(window.crypto&&crypto.subtle){
            const d=await crypto.subtle.digest('SHA-256',rustBytes);
            if(token!==genToken)return;
            if(toHex(d)!==RUST_EGTB_SHA256)throw dataError('Rust残局搜索 WASM SHA-256 不匹配');
          }
          set({ progress:0.35, message:'正在启动后台线程并初始化 WASM（Rust搜索 + 上游小表）…' });`);
  replace("worker.postMessage({ type:'init', wasm:u8.buffer }, [u8.buffer]);",
    "worker.postMessage({ type:'init', wasm:u8.buffer, rust:rustBytes.buffer }, [u8.buffer,rustBytes.buffer]);");
  replace('/* ---- 页面适配层：取代原 worker.js 末尾的消息循环（评估/调度/查表逻辑上面都是作者原样代码） ---- */',
    '/* RUST_EGTB_ADAPTER_BEGIN */\n'+adapter+'\n/* RUST_EGTB_ADAPTER_END */\n/* ---- 页面适配层：保留上游调度和小表，Rust/WASM 接管搜索 ---- */');
  replace('ai_core = await createAICore({ wasmBinary: d.wasm });',
    'if(!d.rust)throw new Error("Rust残局搜索 WASM 缺失");\n      ai_core = await installRustEgtb(await createAICore({ wasmBinary: d.wasm }),d.rust);');
  replace("source: d.source, logicalTicks:d.logicalTicks, elapsedMs: d.ms, engine:'egtb'",
    "source:d.source,logicalTicks:d.logicalTicks,elapsedMs:d.ms,engine:'egtb',backend:'rust-egtb'");
  replace('残局库 · 作者搜索 + 内联小表 · 目标 65536+', '残局库 · Rust搜索 + 内联小表 · 目标 65536+');
  replace('残局库就绪 · 内联 WASM 2.86 MB（2.73 MiB）· 声明初始内存 256 MiB · 后台线程','残局库就绪 · Rust/WASM 搜索 + 原版内联小表 · 后台线程');
  replace('作者的 WASM（含小残局表）已内联在本页面里','Rust 搜索 WASM 与作者原始 WASM 小残局表已内联在本页面里');
  replace('原理：作者的 expectimax + 迭代加深搜索','原理：由原作者算法移植的 Rust/WASM expectimax + 迭代加深搜索');
  replace('</body>',payload+'\n</body>');
}
// Toolchain provenance and source are in rust-egtb/README.md.
fs.writeFileSync(file,html);
console.log('Embedded Rust EGTB:',binary.length,'bytes',sha);
