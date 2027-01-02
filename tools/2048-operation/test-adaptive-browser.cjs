'use strict';
const assert=require('node:assert/strict'),{chromium}=require('playwright'),path=require('node:path'),crypto=require('node:crypto');
const Game=require('../2048-expectimax/expectimax2048.js');
const file=process.env.OPERATION_HTML||path.join(__dirname,'../2048-Operation-65536-Plus.html');
async function run(browser){
 const p=await browser.newPage({viewport:{width:430,height:930}}),errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 await p.route('https://fonts.googleapis.com/**',r=>r.fulfill({status:200,contentType:'text/css',body:''}));
 await p.goto('file://'+file+'?seed=42');
 assert.equal(await p.locator('#rustDepthPolicy2048').inputValue(),'nodes');
 await p.evaluate(()=>{document.querySelector('#rustDepthPolicy2048').value='adaptive';Drafting2048.newGame()});
 assert.equal((await p.evaluate(()=>Drafting2048.getState())).rustDepthPolicy,'adaptive');
 await p.locator('#turboBtn2048').click();await p.locator('#playBtn2048').click();
 await p.waitForFunction(()=>Drafting2048.getState().steps>=100,null,{timeout:180000});
 const state=await p.evaluate(()=>Drafting2048.getState());assert.equal(state.lastSearchBackend,'rust-wasm-adaptive');
 const trace=await p.evaluate(()=>{Drafting2048.stop();return Drafting2048.getTrace().slice(0,101)});
 assert.equal(trace.length,101);assert.deepEqual(errors,[]);
 let rng=Game.createRng(42),board=Game.initialBoard(rng),score=0;
 for(const s of trace.slice(1)){const d=['up','right','down','left'].indexOf(s.dir),m=Game.move(board,d);assert(m.moved);board=Game.spawn(m.board,rng).board;score+=m.score;assert.deepEqual(s.board,board);assert.equal(s.score,score)}
 await p.close();return trace;
}
(async()=>{
 const b=await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE||undefined,headless:true,args:['--no-sandbox','--disable-dev-shm-usage']});
 try{const a=await run(b),c=await run(b);assert.deepEqual(a,c);console.log('Adaptive browser 100-step replay SHA256',crypto.createHash('sha256').update(JSON.stringify(a)).digest('hex'))}
 finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
