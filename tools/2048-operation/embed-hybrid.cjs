'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {stage}=require('./sweep/core.cjs');
const file=process.argv[2]||path.join(__dirname,'../2048-Operation-65536-Plus.html');
let h=fs.readFileSync(file,'utf8');
if(h.includes('option value="hybrid"')){console.log('Hybrid replay already installed');process.exit(0)}
function rep(a,b){assert.equal(h.split(a).length,2,'missing or duplicate anchor: '+a);h=h.replace(a,()=>b)}
rep('<option value="egtb">残局库 · Rust搜索 + 32 MiB内联表 · 目标 65536+</option>',`<option value="egtb">残局库 · Rust搜索 + 32 MiB内联表 · 目标 65536+</option>
              <option value="hybrid">Operation 65536+ · 三阶段混合推理</option>`);
rep("function usingTD(){ return engineEl.value === 'td8'; }\n  function usingEGTB(){ return engineEl.value === 'egtb'; }",`function usingHybrid(){ return engineEl.value === 'hybrid'; }
  function usingTD(){ return engineEl.value === 'td8' || usingHybrid(); }
  function usingEGTB(){ return engineEl.value === 'egtb' || usingHybrid(); }
  ${stage.toString().replace(/^function stage/,'function hybridStage')}`);
rep('tdBoxEl.hidden = usingEGTB(); egtbBoxEl.hidden = !usingEGTB();','tdBoxEl.hidden = usingEGTB() && !usingHybrid(); egtbBoxEl.hidden = !usingEGTB();');
rep('    // Profile is latched at newGame. Never silently update it halfway through a seeded run.','    if(usingHybrid() && (!researchMode || rustDepthPolicy!=="adaptive")){seedStatus.textContent="三阶段混合推理必须启用确定性和上游自适应深度，请先新局。";return;}\n    // Profile is latched at newGame. Never silently update it halfway through a seeded run.');
rep('const handoff = fixedEngine() && tdNeedsHandoff(), useTD = usingTD() && !handoff, useEG = usingEGTB() && !handoff;',`const hybrid = usingHybrid(), phase=hybrid ? hybridStage(snapshotBoard()) : null;
    const handoff=hybrid ? phase==='adaptive' : fixedEngine() && tdNeedsHandoff(),
      useTD=hybrid ? phase==='td' : usingTD() && !handoff,
      useEG=hybrid ? phase==='egtb' : usingEGTB() && !handoff;`);
rep("engineEl.addEventListener('change',()=>{\n    stopAuto(); configureSlider();","engineEl.addEventListener('change',()=>{\n    stopAuto(); if(usingHybrid()){researchInput.checked=true;depthPolicyInput.value='adaptive';} configureSlider();");
rep("stopAuto(); engineEl.value='td8'; configureSlider(); if(egtbClient) egtbClient.unload();","stopAuto(); if(!usingHybrid()){engineEl.value='td8'; if(egtbClient) egtbClient.unload();} configureSlider();");
fs.writeFileSync(file,h);console.log('Hybrid browser replay installed');
