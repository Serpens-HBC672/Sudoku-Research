'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const Game=require('../../2048-expectimax/expectimax2048.js');
const SHA=v=>crypto.createHash('sha256').update(v).digest('hex');
const MODEL_SHA='4e9342fa525ae41d5268e294f396dd066822cd9df88076b864d35f356f3f3297';
const MODEL_URL='https://github.com/Serpens-HBC672/Sudoku-Research/releases/download/2048-model-8x6-0899be24-v1/8x6patt.f32';
const PAGE=path.join(__dirname,'../../2048-Operation-65536-Plus.html');
const MAX_SEED=0xffffffff;
const seedValid=x=>Number.isInteger(x)&&x>=0&&x<=MAX_SEED;
const rank=v=>v?Math.log2(v):0;
// The one authoritative handoff predicate. Return to no earlier engine.
function stage(b){return b.some(x=>x>=65536)||b.filter(x=>x===32768).length>=2?'adaptive':b.includes(32768)?'egtb':'td'}
function readPage(file=PAGE){
 const html=fs.readFileSync(file,'utf8');
 const script=id=>{const m=html.match(new RegExp('<script type="text/plain" id="'+id+'">([\\s\\S]*?)<\\/script>'));assert(m,id);return m[1]};
 const data=id=>Buffer.from(script(id).replace(/\s/g,''),'base64');
 const tdTag=[...html.matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)].find(m=>m[2].startsWith('window.__NTUPLE_WORKER_SOURCE__'))?.[2];assert(tdTag);
 const win={};new Function('window',tdTag)(win);const td=win.__NTUPLE_WORKER_SOURCE__;assert(typeof td==='string');
 const metadata={schema:1,policy:'TD8-2ply-critical3->L3f256-32MiB-virtualClock->nneonneo-adaptive-v1',model:MODEL_SHA,
  td:SHA(td),tdHot:SHA(fs.readFileSync(path.join(__dirname,'td-hot.cjs'))),egtbWorker:SHA(script('egtbWorkerSrc')),egtbWasm:SHA(data('egtbWasmB64')),rustEgtb:SHA(data('rustEgtbWasmB64')),
  extension:SHA(data('egtbExtensionGzipB64')),rustAdaptive:SHA(data('rustHeuristicWasmB64')),
  rules:SHA(fs.readFileSync(require.resolve('../../2048-expectimax/expectimax2048.js'))),
  harness:SHA(fs.readFileSync(__filename)),runner:SHA(fs.readFileSync(path.join(__dirname,'run.cjs'))),runtime:process.versions.v8};
 const id=SHA(JSON.stringify(metadata));return {html,script,data,td,metadata,id};
}
function fresh(seed){
 assert(seedValid(seed));const rng=Game.createRng(seed),b=Game.initialBoard(rng);
 return {seed,b,score:0,steps:0,moves:'',phaseCounts:{td:0,egtb:0,adaptive:0},milestones:{},rng};
}
function advance(s,d){
 assert(Number.isInteger(d)&&d>=0&&d<4);const mode=stage(s.b);
 const m=Game.move(s.b,d);assert(m.moved,'illegal move at seed '+s.seed+' step '+s.steps);
 s.score+=m.score;s.b=Game.spawn(m.board,s.rng).board;s.steps++;s.moves+=d;s.phaseCounts[mode]++;
 if(s.b.includes(32768)&&s.milestones.first32768===undefined)s.milestones.first32768=s.steps;
 if((s.b.filter(x=>x===32768).length>=2||s.b.some(x=>x>=65536))&&s.milestones.second32768===undefined)s.milestones.second32768=s.steps;
 if(s.b.some(x=>x>=65536)&&s.milestones.first65536===undefined)s.milestones.first65536=s.steps;
 if(s.b.some(x=>x>=131072)&&s.milestones.first131072===undefined)s.milestones.first131072=s.steps;
}
function state(s,id){return {campaign:id,seed:s.seed,board:s.b,score:s.score,steps:s.steps,rngDraws:4+2*s.steps,phaseCounts:s.phaseCounts,milestones:s.milestones,maxTile:Math.max(...s.b),traceSha256:SHA(s.moves)}}
function checkpoint(s,id){return {...state(s,id),moves:s.moves}}
function resume(c,id){
 assert.equal(c.campaign,id);assert(seedValid(c.seed));assert(typeof c.moves==='string'&&/^[0-3]*$/.test(c.moves));assert.equal(c.moves.length,c.steps);
 const s=fresh(c.seed);for(const d of c.moves)advance(s,Number(d));
 assert.deepEqual(checkpoint(s,id),c,'checkpoint replay mismatch');return s;
}
const terminal=b=>![0,1,2,3].some(d=>Game.move(b,d).moved);
function record(s,id){
 assert(terminal(s.b),'not terminal');const r={...state(s,id),status:'complete'};
 // Store a complete move trace for any successful 65536+ game.
 if(r.maxTile>=65536)r.moves=s.moves;
 validateRecord(r,id);return r;
}
function validateRecord(r,id){
 assert.equal(r.campaign,id);assert(seedValid(r.seed));assert.equal(r.status,'complete');assert(Array.isArray(r.board)&&r.board.length===16);
 assert(Number.isSafeInteger(r.steps)&&r.steps>=0&&r.steps<=1048576);assert.equal(r.rngDraws,4+2*r.steps);
 assert(r.board.every(v=>v===0||Number.isInteger(Math.log2(v))&&v>=2&&v<=131072));
 assert.equal(Math.max(...r.board),r.maxTile);assert(terminal(r.board));
 assert.equal(Object.values(r.phaseCounts).reduce((a,b)=>a+b,0),r.steps);assert(/^[a-f0-9]{64}$/.test(r.traceSha256));
 const rng=Game.createRng(r.seed);let mass=0,fours=0;
 for(let i=0;i<r.steps+2;i++){rng();const v=rng()<.9?2:4;mass+=v;if(v===4)fours++}
 assert.equal(r.board.reduce((a,b)=>a+b,0),mass,'spawn mass');
 assert.equal(r.score,r.board.reduce((a,b)=>a+(b?(rank(b)-1)*b:0),0)-4*fours,'score identity');
 if(r.maxTile>=65536){assert.equal(typeof r.moves,'string');const {status,...c}=r;resume(c,id)}else assert(!('moves' in r));
}
function atomic(file,value){
 fs.mkdirSync(path.dirname(file),{recursive:true});const tmp=file+'.'+process.pid+'.tmp';fs.writeFileSync(tmp,value);fs.renameSync(tmp,file);
}
function jsonl(file){return fs.existsSync(file)?fs.readFileSync(file,'utf8').split(/\r?\n/).filter(Boolean).map(JSON.parse):[]}
function readLedger(dir,id){const m=new Map();for(const r of jsonl(path.join(dir,'completed.jsonl'))){validateRecord(r,id);assert(!m.has(r.seed),'duplicate seed');m.set(r.seed,r)}return m}
function readCheckpoint(dir,seed,id){
 const f=path.join(dir,'checkpoints',seed+'.json');if(!fs.existsSync(f))return null;
 return resume(JSON.parse(fs.readFileSync(f,'utf8')),id);
}
module.exports={Game,SHA,MODEL_SHA,MODEL_URL,PAGE,MAX_SEED,seedValid,stage,rank,readPage,fresh,advance,state,checkpoint,resume,terminal,record,validateRecord,atomic,jsonl,readLedger,readCheckpoint};
