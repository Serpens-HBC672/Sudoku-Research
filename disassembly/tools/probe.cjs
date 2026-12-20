const fs=require('node:fs');
const [mode, input='sudoku_wasm.wasm', ...params] = process.argv.slice(2);
const b=fs.readFileSync(input);
let hits=null;
const hostCalls=new Map();
let p=8; const u=()=>{let v=0,k=0,c;do{c=b[p++];v+=(c&127)*2**k;k+=7}while(c&128);return v};
const s=()=>{let n=u();p+=n;return b.toString('utf8',p-n,p)};
const t=[], f=[], im=[], ex=[];
while(p<b.length){let id=b[p++],n=u(),end=p+n;
if(id===1){const count=u();for(let i=0;i<count;i++){if(b[p++]!==96)throw Error();const a=Array.from({length:u()},()=>b[p++]),r=Array.from({length:u()},()=>b[p++]);t.push([a,r])}}
if(id===2){const count=u();for(let i=0;i<count;i++){const mod=s(),name=s(),kind=b[p++];if(kind!==0)throw Error();const typ=u();f.push(typ);im.push([name,typ])}}
if(id===3){const count=u();for(let i=0;i<count;i++)f.push(u())}
if(id===7){const count=u();for(let i=0;i<count;i++)ex.push([s(),b[p++],u()])}
p=end;
}
const format=n=>t[n]?.map(a=>a.map(x=>({127:'i32',126:'i64',125:'f32',124:'f64'})[x]||x).join(',')).join(' -> ');
const a={}, methods={};let inst,ctor;
const mem=()=>Buffer.from(inst.exports.C.buffer);
const str=n=>{const m=mem();return m.toString('utf8',n,m.indexOf(0,n));};
for(const [name,typ] of im)a[name]=(...args)=>{
 if(name==='e' && args[0]<0){const id=-1-args[0];if(hits)hits.set(id,(hits.get(id)??0)+1);return;}
 if(hits)hostCalls.set(name,(hostCalls.get(name)??0)+1);
 if(name==='b')methods[str(args[1])]={invoke:args[5],context:args[6],types:Array.from({length:args[2]},(_,i)=>mem().readUInt32LE(args[3]+4*i))};
 if(name==='A')ctor=[args[4],args[5]];
 if(name==='a')throw Error('WASM C++ exception '+args.join(','));
 if(name==='q'){try{const m=inst.exports.C;const pages=Math.ceil((args[0]-m.buffer.byteLength)/65536);if(pages>0&&args[0]<536870912)m.grow(pages);return +(m.buffer.byteLength>=args[0]);}catch{return 0;}}
 if(name==='r')throw Error('wasm abort');
 if(name==='i')return 0;
 if(t[typ][1][0]===126)return 0n;return 0;
};
inst=new WebAssembly.Instance(new WebAssembly.Module(b),{a});const {D,E,F,G,H}=inst.exports;D();
const obj=F.get(ctor[0])(ctor[1]);
function call(name,...args){
 const {invoke,context}=methods[name];
 return F.get(invoke)(context,obj,...args);
}
function bytes(p){const m=mem(), n=m.readUInt32LE(p);if(n>1e7||!p)throw Error('bad pointer '+p+' '+n);return m.toString('utf8',p+4,p+4+n);}
function string(s){const x=Buffer.from(s); const p=G(x.length+5); if(!p)throw Error('allocate');const m=mem();m.writeUInt32LE(x.length,p);x.copy(m,p+4);m[p+4+x.length]=0;return p}
const json=(name,...args)=>{const p=call(name,...args);const data=JSON.parse(bytes(p));H(p);return data};
function work(name,...args) {
  hits=new Map();hostCalls.clear();
  try {
    const result=json(name,...args);
    return {method:name,result,entries:[...hits],hostCalls:[...hostCalls]};
  } finally {hits=null;}
}
function load(givens,grid=givens,masks=null) {
  const g=givens.replaceAll('0','.'), v=grid.replaceAll('0','.');
  const init=json('import_puzzle_json',string(g));
  if(!init.ok||init.solutionCount!==1)throw Error(JSON.stringify(init).slice(0,250));
  for(let i=0;i<81;i++)if(g[i]==='.'&&v[i]!=='.')json('set_value_json',i,+v[i]);
  let live=json('state_json');
  if(live.board!==v||live.givens!==g)throw Error('board/givens mismatch');
  if(masks){
    for(const [i,c] of live.cells.entries())if(!c.value)for(const x of c.candidates)
      if(!(masks[i]&(1<<(x-1))))json('toggle_candidate_json',i,x);
    live=json('state_json');
    if(live.cells.some((c,i)=>c.candidates.reduce((m,x)=>m|(1<<(x-1)),0)!==masks[i]))
      throw Error('candidate masks mismatch');
  }
  return init;
}
const emit=(v)=>console.log(JSON.stringify(v,null,2));
if(mode==='abi'){
  for(const m of Object.values(methods)){
    m.contextWords=[0,4].map(x=>mem().readUInt32LE(m.context+x));
  }
  emit({exports:ex,imports:im,constructor:ctor,methods});
}else if(mode==='read-cstrings'){
  const m=mem(); const out={};
  for(const raw of params){const n=+raw,end=m.indexOf(0,n);
    if(n>=1024&&end-n>=3&&end-n<=120&&m.subarray(n,end).every(x=>x>=32&&x<=126))out[raw]=m.toString('ascii',n,end);
  }
  emit(out);
}else if(mode==='anchors'){
  const wanted=params; const m=mem(); const all={};
  for(const key of wanted){const q=Buffer.from(key+'\0');let offset=-1;
    while((offset=m.indexOf(q,offset+1))!==-1){
      if(offset===0||m[offset-1]===0){(all[key]??=[]).push(offset);}
    }
  }
  emit(all);
}else if(mode==='catalog'){
  emit(work('techniques_json'));
}else if(mode==='mask-scan'){
  const fixture=JSON.parse(fs.readFileSync(params[0],'utf8'));
  load(fixture.givens,fixture.grid,fixture.masks);
  const fn=params[1]==='Q'?'qiu_deadly_patterns_json':'deadly_patterns_json';
  const n=Number(params[1]);
  const runs=[0,1,2,4,8,16,32,64,128,n?31:255].map(x=>{
    const r=json(fn,...(n?[n,x,20]:[x,20]));return {mask:x,ok:r.ok,steps:r.steps,error:r.errorCode,types:r.path?.map(p=>p.step.description.split(':')[0])};
  });
  emit(runs);
}else if(mode==='fixture'){
  const fixture=JSON.parse(fs.readFileSync(params[0],'utf8'));
  const init=load(fixture.givens,fixture.grid,fixture.masks);
  const found=[work('deadly_patterns_json',3,31,20),work('deadly_patterns_json',4,31,20),work('qiu_deadly_patterns_json',255,20)];
  emit({solution:init.solution,expect:fixture.expect,found});
}else if(mode==='first'){
  const g=params[0];
  if(!/^[0-9.]{81}$/.test(g))throw Error('expected 81-char givens');
  load(g);
  emit(work('next_step_json'));
}else if(mode==='all'){
  const g=params[0];
  if(!/^[0-9.]{81}$/.test(g))throw Error('expected 81-char givens');
  load(g);
  emit(work('all_steps_json'));
}else{
  throw Error('usage: node probe.cjs abi|catalog|fixture|first|all [wasm] [fixture or puzzle]');
}
