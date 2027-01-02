'use strict';
// Install the optional upstream-style depth policy in the already embedded page.
const fs=require('fs'),path=require('path'),assert=require('assert/strict');
const file=process.argv[2]||path.join(__dirname,'../2048-Operation-65536-Plus.html');
let html=fs.readFileSync(file,'utf8');
if(html.includes('id="rustDepthPolicy2048"')){console.log('Adaptive UI already installed');process.exit(0)}
function rep(old,replacement){assert.equal(html.split(old).length,2,'missing or duplicate anchor: '+old);html=html.replace(old,()=>replacement)}
rep('<label for="nodes2048">传统搜索每步节点预算</label>',`<label for="rustDepthPolicy2048">传统搜索深度策略</label>
              <select id="rustDepthPolicy2048"><option value="nodes" selected>固定节点（基线）</option><option value="adaptive">上游自适应深度（实验）</option></select>
              <label for="nodes2048">传统搜索每步节点预算（固定节点模式）</label>`);
rep('双32K以后由五位棋盘搜索接手，直至游戏结束。','上游自适应模式以不同非零方块种类数减2（最低3）设深度，整轮完成，不受节点预算限制；仅在后台线程执行。双32K以后由五位棋盘搜索接手，直至游戏结束。');
rep('const d=wasm.search(rows[0],rows[1],rows[2],rows[3],opts.nodeBudget);',`const adaptive=opts.depthPolicy==='adaptive';
      const d=adaptive?wasm.search_adaptive(rows[0],rows[1],rows[2],rows[3]):wasm.search(rows[0],rows[1],rows[2],rows[3],opts.nodeBudget);`);
rep("backend:'rust-wasm'};","backend:adaptive?'rust-wasm-adaptive':'rust-wasm'};");
rep('if(req.options && req.options.nodeBudget !== undefined){\n          try {','if(req.options && req.options.nodeBudget !== undefined){\n          if(req.options.depthPolicy==="adaptive"){finish(req,{dir:null,error:"上游自适应深度需要后台 Worker，避免长搜索阻塞页面"});return;}\n          try {');
rep("const nodesInput = document.getElementById('nodes2048');","const nodesInput = document.getElementById('nodes2048');\n  const depthPolicyInput=document.getElementById('rustDepthPolicy2048');");
rep('nodeBudget = 500000, trajectory = []','nodeBudget = 500000, rustDepthPolicy = "nodes", trajectory = []');
rep('researchMode = researchInput.checked; nodeBudget = n;','researchMode = researchInput.checked; nodeBudget = n; rustDepthPolicy = depthPolicyInput.value;');
rep('Number(nodesInput.value) !== nodeBudget){','Number(nodesInput.value) !== nodeBudget || depthPolicyInput.value !== rustDepthPolicy){');
rep('const searchOptions = researchMode ? {nodeBudget:nodeLimit(handoff)} : undefined;','const searchOptions = researchMode ? {nodeBudget:nodeLimit(handoff),depthPolicy:rustDepthPolicy} : undefined;');
rep("const depth = (res.backend === 'rust-wasm' ? 'Rust/WASM · ' : '')","const depth = (res.backend === 'rust-wasm-adaptive' ? 'Rust/WASM · 上游自适应 · ' : res.backend === 'rust-wasm' ? 'Rust/WASM · ' : '')");
rep("(res.nodes||0).toLocaleString() + '/' + nodeLimit(handoff).toLocaleString()","(res.nodes||0).toLocaleString() + (rustDepthPolicy==='adaptive'?'（整轮）':'/' + nodeLimit(handoff).toLocaleString())");
rep("nodesInput.addEventListener('change', ()=>{stopAuto();});","nodesInput.addEventListener('change', ()=>{stopAuto();});\n  depthPolicyInput.addEventListener('change',()=>{stopAuto();});");
rep('researchMode,nodeBudget,lastSearchBackend}),','researchMode,nodeBudget,rustDepthPolicy,lastSearchBackend}),');
fs.writeFileSync(file,html);
console.log('Adaptive depth policy UI installed');
