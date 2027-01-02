'use strict';
// Exact, generated addressing for the pinned 8x6 feature order. The browser
// remains the independent baseline; this patch is applied only to headless TD.
const assert=require('node:assert/strict');
const patterns=['012456','456789','012345','234569','01259a','345678','134567','01489a'];
function featureExpressions(){
 let map=Array.from({length:16},(_,i)=>i),sym=[];
 for(let r=0;r<4;r++){sym.push(map.slice());sym.push(Array.from({length:16},(_,i)=>map[(i&12)+3-(i&3)]));map=Array.from({length:16},(_,i)=>map[(3-(i&3))*4+(i>>>2)])}
 const expr=(p,s)=>{
  const groups=new Map();[...p].forEach((c,k)=>{const i=s[parseInt(c,16)],word=i<8?'lo':'hi',source=(i&7)*4,dest=k*4,shift=dest-source,key=word+':'+shift;
   groups.set(key,(groups.get(key)||0)|(15<<dest))});
  return [...groups].map(([key,mask])=>{const [w,v]=key.split(':'),d=Number(v),shift=d>0?`(${w}<<${d})`:d<0?`(${w}>>>${-d})`:w;return `(${shift}&${mask})`}).join('|')
 };
 return patterns.flatMap((p,i)=>sym.map(s=>`sum+=t${i}[${expr(p,s)}];`)).join('\n');
}
function patchTD(src,{unroll=true,cache=true,fastLoad=true,fastMoves=true,cacheBits=16}={}){
 assert(Number.isInteger(cacheBits)&&cacheBits>=12&&cacheBits<=19);const slots=2**cacheBits;
 const rep=(a,b)=>{assert.equal(src.split(a).length,2,'TD source anchor '+a.slice(0,80));src=src.replace(a,()=>b)};
 rep('function evaluatePackedUnchecked(model,lo,hi){','function evaluatePackedReference(model,lo,hi){');
 const fit=`model.patterns.length===8&&model.patterns.join(',')===${JSON.stringify(patterns.join(','))}`;
 const body=`
  function evaluate8Unrolled(model,lo,hi){
    const ${patterns.map((_,i)=>`t${i}=model.tables[${i}]`).join(',')};
    let sum=0;
    ${featureExpressions()}
    if(!Number.isFinite(sum))throw new Error('Model contains a non-finite weight at an evaluated feature.');
    return sum;
  }
  function evaluatePackedUnchecked(model,lo,hi){
    if(model._operationFast===undefined){
      model._operationFast=${fit};
      ${cache?`if(model._operationFast)model._operationCache={lo:new Uint32Array(${slots}),hi:new Uint32Array(${slots}),values:new Float64Array(${slots}),valid:new Uint8Array(${slots})};`:""}
    }
    if(!model._operationFast)return evaluatePackedReference(model,lo,hi);
    ${cache?`const c=model._operationCache;
    const slot=((Math.imul(lo,0x9e3779b1)^Math.imul(hi,0x85ebca6b))>>>${32-cacheBits});
    if(c.valid[slot]&&c.lo[slot]===lo&&c.hi[slot]===hi)return c.values[slot];
    const sum=${unroll?'evaluate8Unrolled':'evaluatePackedReference'}(model,lo,hi);
    c.lo[slot]=lo;c.hi[slot]=hi;c.values[slot]=sum;c.valid[slot]=1;
    return sum;`:`return ${unroll?'evaluate8Unrolled':'evaluatePackedReference'}(model,lo,hi);`}
  }
  `;
 rep('  class NTupleModel{',body+'  class NTupleModel{');
 if(fastMoves){
  rep('_internals: Object.freeze({pack, unpack, movePacked, evaluatePacked:', '_internals: Object.freeze({pack, unpack, movePacked, fastMove, outLo:()=>outLo, outHi:()=>outHi, evaluatePacked:');
  const a='const[nl,nh]=Game._internals.movePacked(lo,hi,d);';
  assert.equal(src.split(a).length,3);
  src=src.split(a).join('Game._internals.fastMove(lo,hi,d);const nl=Game._internals.outLo(),nh=Game._internals.outHi();');
  rep('function countRank15(lo,hi){let n=0;for(let i=0;i<8;i++){if(((lo>>>(i*4))&15)===15)n++;if(((hi>>>(i*4))&15)===15)n++;}return n;}',
      'function countRank15(lo,hi){const f=x=>{let a=~x;let b=~(a|(a>>>1)|(a>>>2)|(a>>>3))&0x11111111;return Math.imul(b,0x11111111)>>>28;};return f(lo)+f(hi);}');
  rep('for(let i=0;i<8;i++)if(((lo>>>(i*4))&15)>=this.targetRank||((hi>>>(i*4))&15)>=this.targetRank)return evaluateTrusted(this.model,lo,hi);','if(!this.handoffPair)for(let i=0;i<8;i++)if(((lo>>>(i*4))&15)>=this.targetRank||((hi>>>(i*4))&15)>=this.targetRank)return evaluateTrusted(this.model,lo,hi);');
 }
 if(fastLoad){
  const start=src.indexOf("      if (!(file instanceof Blob) || file.size !== spec.bytes)");
  const end=src.indexOf('      const model = new NTuple2048.NTupleModel(tables, spec.patterns);',start);
  assert(start>=0&&end>start);
  src=src.slice(0,start)+`      if (new Uint8Array(new Uint32Array([0x01020304]).buffer)[0] !== 4) throw new Error('little endian model required');
      const bytes=globalThis.__operationLoadModel(msg.modelPath,spec.bytes,spec.sha256);
      const tables=spec.patterns.map((_,i)=>new Float32Array(bytes.buffer,bytes.byteOffset+i*16777216*4,16777216));
`+src.slice(end);
 }
 return src;
}
module.exports={patchTD};
