'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const path=require('node:path');
const crypto=require('node:crypto');
const Game=require('../2048-expectimax/expectimax2048.js');
const file=process.env.OPERATION_HTML||path.join(__dirname,'..','2048-Operation-65536-Plus.html');
const url='file://'+file+'?seed=42';
const sha=trace=>crypto.createHash('sha256').update(JSON.stringify(trace)).digest('hex');
async function run(browser, engine, rate, moves, modelFile){
  const page=await browser.newPage({viewport:{width:430,height:930}});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.route('https://fonts.googleapis.com/**',r=>r.fulfill({status:200,contentType:'text/css',body:''}));
  await page.goto(url);
  await page.evaluate(()=>{document.querySelector('#nodes2048').value='10000';Drafting2048.newGame();});
  const initial=await page.evaluate(()=>Drafting2048.getState());
  assert.equal(initial.seed,42); assert.equal(initial.rngDraws,4); assert.deepEqual(initial.board,Game.initialBoard(Game.createRng(42)));
  const options=await page.locator('#engine2048 option').count(); assert.equal(options,4);
  if(engine==='egtb'){
    await page.locator('#engine2048').selectOption('egtb');
    await page.waitForFunction(()=>document.querySelector('#egtbStatus2048').dataset.state==='ready',null,{timeout:90000});
  }else if(engine==='td8'){
    await page.locator('#modelFile2048').setInputFiles(modelFile);
    await page.waitForFunction(()=>document.querySelector('#modelStatus2048').dataset.state==='ready',null,{timeout:120000});
  }
  const session=await page.context().newCDPSession(page);
  await session.send('Emulation.setCPUThrottlingRate',{rate});
  await page.locator('#turboBtn2048').click();
  await page.locator('#playBtn2048').click();
  await page.waitForFunction(n=>Drafting2048.getState().steps>=n,moves,{timeout:180000});
  const backend=await page.evaluate(()=>Drafting2048.getState().lastSearchBackend);
  assert.equal(backend,engine==='heuristic'?'rust-wasm':engine==='egtb'?'rust-egtb':'td8','actual running backend');
  const trace=await page.evaluate(n=>{Drafting2048.stop();return Drafting2048.getTrace().slice(0,n+1);},moves);
  const phase1Hashes={heuristic:'1e0f66ebf5d6cd13f610bfef6334b34bcbe27055f521af1b63c09fa3e72d50a6',egtb:'ffd9fcd1fdc907ec7b32ba65b0760cc817f954ea7c1080e8cc181997b0a1dd17',td8:'eba9845a2124066a1cd38d87cda78d784cac38a2d386f101a713316b13a2296b'};
  assert.equal(sha(trace),phase1Hashes[engine],'phase-one trajectory parity');
  assert.equal(trace.length,moves+1); assert.deepEqual(errors,[]);
  // Verify every realized direction and RNG spawn against the existing benchmark implementation.
  let rng=Game.createRng(42),board=Game.initialBoard(rng),score=0;
  for(const step of trace.slice(1)){
    const d=['up','right','down','left'].indexOf(step.dir),r=Game.move(board,d);
    assert(r.moved);score+=r.score;board=Game.spawn(r.board,rng).board;
    assert.deepEqual(step.board,board);assert.equal(step.score,score);
    assert.equal(step.rngDraws,4+2*step.steps);
  }
  if(process.env.OPERATION_SCREENSHOT && engine==='heuristic' && rate===1) await page.screenshot({path:process.env.OPERATION_SCREENSHOT,fullPage:true});
  console.log(engine,backend,'page throttle',rate,'steps',moves,'SHA256',sha(trace));
  await page.close();
  return trace;
}
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE||undefined,headless:true,args:['--no-sandbox','--disable-dev-shm-usage']});
  try {
    for(const [engine,moves] of [['heuristic',100],['egtb',20],...(process.argv[2]?[['td8',20]]:[])]){
      const a=await run(browser,engine,1,moves,process.argv[2]);
      const b=await run(browser,engine,4,moves,process.argv[2]);
      assert.deepEqual(a,b,engine+' trajectory mismatch');
    }
  } finally{await browser.close();}
  console.log('Browser deterministic smoke tests passed');
})().catch(e=>{console.error(e);process.exitCode=1;});
