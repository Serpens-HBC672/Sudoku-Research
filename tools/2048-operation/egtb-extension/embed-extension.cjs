'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),zlib=require('node:zlib');
const dir=process.argv[2],file=process.argv[3]||path.resolve(__dirname,'../../2048-Operation-65536-Plus.html');
if(!dir)throw Error('Usage: node embed-extension.cjs distill-output [html]');
const manifest=JSON.parse(fs.readFileSync(path.join(dir,'manifest.json'),'utf8'));
const compressed=fs.readFileSync(path.join(dir,'egtb-extension-256.bin.gz'));
const raw=zlib.gunzipSync(compressed),sha=x=>crypto.createHash('sha256').update(x).digest('hex');
if(sha(raw)!==manifest.raw_sha256||sha(compressed)!==manifest.gzip_sha256||raw.length!==manifest.raw_bytes||raw.readUInt32LE(12)!==manifest.records)throw Error('Manifest mismatch');
if(manifest.total_uncompressed_data_bytes!==raw.length+2806535||manifest.total_uncompressed_data_bytes>32*1024*1024)throw Error('Table budget exceeded');
if(!process.env.EGTB_PILOT && 32*1024*1024-manifest.total_uncompressed_data_bytes>=6)throw Error('32 MiB table not filled with genuine data');
let html=fs.readFileSync(file,'utf8');
const adapter=fs.readFileSync(path.join(__dirname,'../rust-egtb/adapter.js'),'utf8');
const payload='<script type="text/plain" id="egtbExtensionGzipB64">\n'+compressed.toString('base64').match(/.{1,120}/g).join('\n')+'\n</script>';
const tag=/<script type="text\/plain" id="egtbExtensionGzipB64">[\s\S]*?<\/script>/;
const R=(a,b)=>{if(!html.includes(a))throw Error('Missing anchor: '+a.slice(0,100));html=html.replace(a,()=>b)};
const meta='const EGTB_EXTENSION_META = '+JSON.stringify({raw_bytes:raw.length,records:manifest.records,raw_sha256:manifest.raw_sha256,gzip_sha256:manifest.gzip_sha256})+';';
html=html.replace(/\/\* RUST_EGTB_ADAPTER_BEGIN \*\/[\s\S]*?\/\* RUST_EGTB_ADAPTER_END \*\//,()=> '/* RUST_EGTB_ADAPTER_BEGIN */\n'+adapter+'\n/* RUST_EGTB_ADAPTER_END */');
if(tag.test(html)){
  html=html.replace(tag,()=>payload);html=html.replace(/const EGTB_EXTENSION_META = \{[^}]+\};/,()=>meta);
}else{
  R("const RUST_EGTB_SHA256 = '"+'dd83dc3945c356c5be8967fe34be9869d78b8c84e9afc7c040711638d53375d7'+"';",
    "const RUST_EGTB_SHA256 = 'dd83dc3945c356c5be8967fe34be9869d78b8c84e9afc7c040711638d53375d7';\n  "+meta);
  R("const wasmEl = document.getElementById('egtbWasmB64'), srcEl = document.getElementById('egtbWorkerSrc'), rustEl = document.getElementById('rustEgtbWasmB64');",
    "const wasmEl = document.getElementById('egtbWasmB64'), srcEl = document.getElementById('egtbWorkerSrc'), rustEl = document.getElementById('rustEgtbWasmB64'), extEl=document.getElementById('egtbExtensionGzipB64');");
  R('if(!wasmEl || !srcEl || !rustEl){','if(!wasmEl || !srcEl || !rustEl || !extEl){');
  R("          set({ progress:0.35, message:'正在启动后台线程并初始化 WASM（Rust搜索 + 上游小表）…' });",
    `          set({progress:0.33,message:'正在解压并校验32 MiB残局库…'});
          const packed=atob(extEl.textContent.replace(/\\s+/g,''));
          const extCompressed=new Uint8Array(packed.length);
          for(let i=0;i<packed.length;i++)extCompressed[i]=packed.charCodeAt(i);
          if(window.crypto&&crypto.subtle){
            const dig=await crypto.subtle.digest('SHA-256',extCompressed);
            if(token!==genToken)return;
            if(toHex(dig)!==EGTB_EXTENSION_META.gzip_sha256)throw dataError('扩展残局库压缩数据校验失败');
          }
          if(typeof DecompressionStream!=='function')throw Error('当前浏览器不支持gzip解压');
          const extension=await new Response(new Blob([extCompressed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
          if(token!==genToken)return;
          if(extension.byteLength!==EGTB_EXTENSION_META.raw_bytes)throw dataError('扩展残局库大小错误');
          if(window.crypto&&crypto.subtle){
            const dig=await crypto.subtle.digest('SHA-256',extension);
            if(token!==genToken)return;
            if(toHex(dig)!==EGTB_EXTENSION_META.raw_sha256)throw dataError('扩展残局库原始数据校验失败');
          }
          set({progress:0.70,message:'正在启动后台线程并初始化 WASM（Rust搜索 + 扩展残局库）…'});`);
  R("worker.postMessage({ type:'init', wasm:u8.buffer, rust:rustBytes.buffer }, [u8.buffer,rustBytes.buffer]);",
    "worker.postMessage({type:'init',wasm:u8.buffer,rust:rustBytes.buffer,extension},[u8.buffer,rustBytes.buffer,extension]);");
  R("ai_core = await installRustEgtb(await createAICore({ wasmBinary: d.wasm }),d.rust);",
    "ai_core = await installRustEgtb(await createAICore({ wasmBinary: d.wasm }),d.rust,d.extension);");
  R("__post({ type: 'ready' });","__post({type:'ready',extensionCount:ai_core.extensionCount});");
  R("message:'残局库就绪 · Rust/WASM 搜索 + 原版内联小表 · 后台线程'","message:'残局库就绪 · Rust/WASM + '+(d.extensionCount||0).toLocaleString()+' 条扩展记录 · 后台线程'");
  R('残局库 · Rust搜索 + 内联小表 · 目标 65536+','残局库 · Rust搜索 + 32 MiB内联表 · 目标 65536+');
  R('Rust 搜索 WASM 与作者原始 WASM 小残局表已内联在本页面里','Rust 搜索 WASM、作者原始小表和自制 L3f-256 扩展表已内联在本页面里');
  R('</body>',payload+'\n</body>');
}
fs.writeFileSync(file,html);
console.log('Embedded genuine EGTB extension',manifest.records,'records, raw+old',manifest.total_uncompressed_data_bytes,'bytes, HTML',Buffer.byteLength(html));
