'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),os=require('node:os'),{chromium}=require('playwright'),{spawnSync}=require('node:child_process'),C=require('./core.cjs');
const model=process.argv[2]||process.env.OPERATION_MODEL;assert(model);
(async()=>{
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'2048-browser-hybrid-'));const plan=path.join(root,'plan.json');fs.writeFileSync(plan,'[42]\n');
 const r=spawnSync(process.execPath,[path.join(__dirname,'run.cjs'),'--model',model,'--plan',plan,'--base',root,'--out',root,'--budget-seconds','120','--test-stop-after-moves','200'],{stdio:'inherit'});assert.equal(r.status,0);
 const cp=JSON.parse(fs.readFileSync(path.join(root,'checkpoints/42.json'),'utf8'));
 const browser=await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE||undefined,headless:true,args:['--no-sandbox','--disable-dev-shm-usage']});
 try{
  const p=await browser.newPage({viewport:{width:430,height:930}}),errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.route('https://fonts.googleapis.com/**',r=>r.fulfill({status:200,contentType:'text/css',body:''}));
  await p.goto('file://'+C.PAGE+'?seed=42');
  await p.locator('#engine2048').selectOption('hybrid');
  await p.locator('#modelFile2048').setInputFiles(model);
  await p.waitForFunction(()=>document.querySelector('#modelStatus2048').dataset.state==='ready'&&document.querySelector('#egtbStatus2048').dataset.state==='ready',null,{timeout:180000});
  await p.evaluate(()=>Drafting2048.newGame());
  assert.equal((await p.evaluate(()=>Drafting2048.getState())).engine,'hybrid');
  assert.equal((await p.evaluate(()=>Drafting2048.getState())).rustDepthPolicy,'adaptive');
  await p.locator('#turboBtn2048').click();await p.locator('#playBtn2048').click();
  await p.waitForFunction(()=>Drafting2048.getState().steps>=200,null,{timeout:180000});
  const trace=await p.evaluate(()=>{Drafting2048.stop();return Drafting2048.getTrace().slice(0,201)});
  assert.deepEqual(errors,[]);assert.equal(trace.length,201);
  const moves=trace.slice(1).map(s=>['up','right','down','left'].indexOf(s.dir)).join('');
  assert.equal(moves,cp.moves);assert.deepEqual(trace.at(-1).board,cp.board);assert.equal(trace.at(-1).score,cp.score);
  console.log('Browser hybrid and headless 200-step TD prefix identical');
 } finally {await browser.close();fs.rmSync(root,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1})
