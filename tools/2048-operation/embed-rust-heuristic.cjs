'use strict';
// Rebuild the single-file HTML from the tested Rust/WASM binary; original page is untouched.
// Usage: node tools/2048-operation/embed-rust-heuristic.cjs path/to/engine.wasm [path/to/page.html]
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const wasmPath=process.argv[2];
if(!wasmPath)throw Error('Specify the compiled heuristic .wasm');
const file=process.argv[3]||path.join(__dirname,'..','2048-Operation-65536-Plus.html');
let html=fs.readFileSync(file,'utf8');
const binary=fs.readFileSync(wasmPath);
const module_=new WebAssembly.Module(binary);
const names=new Set(WebAssembly.Module.exports(module_).map(x=>x.name));
for(const name of ['init','search','result_depth','result_nodes','result_value','result_tt_hits','result_forced'])if(!names.has(name))throw Error('WASM ABI missing '+name);
if(WebAssembly.Module.imports(module_).length)throw Error('Unexpected WASM imports');
const sha=crypto.createHash('sha256').update(binary).digest('hex');
const payload='<script type="text/plain" id="rustHeuristicWasmB64">\n'+binary.toString('base64').match(/.{1,120}/g).join('\n')+'\n</script>';
const tag=/<script type="text\/plain" id="rustHeuristicWasmB64">[\s\S]*?<\/script>/;
const replace=(old,newText)=>{
  if(!html.includes(old))throw Error('Expected page anchor missing: '+old.slice(0,100));
  html=html.replace(old,()=>newText);
};
if(tag.test(html)){
  html=html.replace(tag,()=>payload);
  html=html.replace(/Rust heuristic wasm SHA-256: [a-f0-9]{64}/,()=> 'Rust heuristic wasm SHA-256: '+sha);
}else{
  replace('  function createAIRunner(){', `  // Rust heuristic wasm SHA-256: ${sha}
  // Research decisions run entirely inside the Rust WASM; legacy clock mode stays a JS oracle.
  function createRustOperationKit(base64){
    const raw=atob(base64.replace(/\\s+/g,''));
    const bytes=new Uint8Array(raw.length);
    for(let i=0;i<raw.length;i++)bytes[i]=raw.charCodeAt(i);
    const wasm=new WebAssembly.Instance(new WebAssembly.Module(bytes),{}).exports;
    if(wasm.init()!==1)throw new Error('Rust/WASM 初始化失败');
    const directions=['up','down','left','right'];
    return {bestMove(rows,opts){
      const d=wasm.search(rows[0],rows[1],rows[2],rows[3],opts.nodeBudget);
      if(d < -1 || d > 3)throw new Error('Rust/WASM 搜索拒绝了请求');
      return {dir:d===-1?null:directions[d],depth:wasm.result_depth()>>>0,nodes:wasm.result_nodes()>>>0,
        value:wasm.result_value(),ttHits:wasm.result_tt_hits()>>>0,forced:!!wasm.result_forced(),backend:'rust-wasm'};
    }};
  }
  let mainRustKit=null;
  function rustHeuristicPayload(){return document.getElementById('rustHeuristicWasmB64').textContent;}
  function createAIRunner(){`);
  const begin=html.indexOf('    function workerSource(){',html.indexOf('function createAIRunner(){'));
  const stop=html.indexOf('    function finish(req, r){',begin);
  if(begin<0||stop<0)throw Error('Worker anchors missing');
  html=html.slice(0,begin)+`    function workerSource(){
      return 'const AI2048Kit = ' + AI2048Kit.toString() + ';\\n' +
        'const createRustOperationKit = ' + createRustOperationKit.toString() + ';\\n' +
        'const rustPayload = ' + JSON.stringify(rustHeuristicPayload()) + ';\\n' + [
        'self.postMessage({type:"alive"});',
        'let jsKit=null, rustKit=null;',
        'self.onmessage = function(e){',
        '  const m = e.data; if(m.cmd !== "move") return;',
        '  try {',
        '    let r;',
        '    if(m.options && m.options.nodeBudget !== undefined) {',
        '      if(!rustKit) rustKit=createRustOperationKit(rustPayload);',
        '      r=rustKit.bestMove(m.rows,m.options);',
        '    } else {',
        '      if(!jsKit) jsKit=AI2048Kit();',
        '      r=Object.assign(jsKit.bestMove(m.rows,m.budgetMs,m.options),{backend:"js-time"});',
        '    }',
        '    self.postMessage(Object.assign({type:"move",id:m.id},r));',
        '  }catch(e){self.postMessage({type:"move",id:m.id,dir:null,error:String(e.message||e)});}',
        '};'
      ].join('\\n');
    }
`+html.slice(stop);
  replace('req.resolve({ dir: r.dir, depth: r.depth, nodes: r.nodes, mode: api.mode });',
    'req.resolve({ dir:r.dir, depth:r.depth, nodes:r.nodes, mode:api.mode, backend:r.backend||"js-time", error:r.error });');
  replace('        if(!mainKit) mainKit = AI2048Kit({lazyBuild: true});',
`        if(req.options && req.options.nodeBudget !== undefined){
          try {
            if(!mainRustKit)mainRustKit=createRustOperationKit(rustHeuristicPayload());
            finish(req,mainRustKit.bestMove(req.rows,req.options));
          }catch(e){finish(req,{dir:null,error:String(e.message||e)});}
          return;
        }
        if(!mainKit) mainKit = AI2048Kit({lazyBuild: true});`);
  replace("else if(res.error) hint2048.textContent = '残局库出错，已停止自动游玩：' + res.error;", "else if(res.error) hint2048.textContent = '求解器出错，已停止自动游玩：' + res.error;");
  replace("const depth = res.depth ? '搜索 ' + res.depth + ' 步深' : '唯一可走';", "const depth = (res.backend === 'rust-wasm' ? 'Rust/WASM · ' : '') + (res.depth ? '搜索 ' + res.depth + ' 步深' : '唯一可走');");
  replace('let currentSeed = 0, rng = null, rngDraws = 0, researchMode = true, nodeBudget = 500000, trajectory = [];',
    'let currentSeed = 0, rng = null, rngDraws = 0, researchMode = true, nodeBudget = 500000, trajectory = [], lastSearchBackend = null;');
  replace('currentSeed = seed; rng = createSeededRng(seed); rngDraws = 0; trajectory = [];',
    'currentSeed = seed; rng = createSeededRng(seed); rngDraws = 0; trajectory = []; lastSearchBackend = null;');
  replace('      if(turbo){\n        moveInstant(res.dir);',
    '      lastSearchBackend = res.backend || res.engine || null;\n      if(turbo){\n        moveInstant(res.dir);');
  replace('seed:currentSeed,rngDraws,researchMode,nodeBudget}),',
    'seed:currentSeed,rngDraws,researchMode,nodeBudget,lastSearchBackend}),');
  replace('确定性模式不依赖设备耗时；种子和配置相同才能完整复现。','确定性模式不依赖设备耗时；传统搜索由 Rust/WASM 执行。种子和配置相同才能完整复现。');
  replace('</body>',payload+'\n</body>');
}
fs.writeFileSync(file,html);
console.log('Embedded Rust heuristic:',binary.length,'bytes',sha);
