import vm from 'node:vm';
import {readFileSync,writeFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
const base=new URL('../../baseline/',import.meta.url);
const mode=process.argv[2]||'directMask';
if(!['arrayMask','directMask'].includes(mode)) throw new Error('arrayMask or directMask');
const html=readFileSync(new URL('wasm-migration/oracle/sudoku.html',base),'utf8');
let src=[...html.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/gi)].map(m=>m[1]).find(s=>s.includes('function candidatesAt')&&s.includes('__SUDOKU_WASM_MIGRATION_TEST_HOOKS__'));
src=src.slice(0,src.indexOf('/* ------------------------------ 事件绑定'));
function patch(a,b){
 if(src.indexOf(a)<0 || src.indexOf(a)!==src.lastIndexOf(a)) throw Error('patch not unique: '+a.slice(0,100));
 src=src.replace(a,b);
}
// Only change the hypothetical-candidate accessor, not any deduction function.
patch('const m = cellMask[r][c];\n    const out = [];\n    for (let d = 1; d <= 9; d++) if (m & (1 << (d - 1))) out.push(d);\n    return out;', 'const m = cellMask[r][c];\n    const out = [];\n    for (let d = 1; d <= 9; d++) if (m & (1 << (d - 1))) out.push(d);\n    out.mask = m;\n    return out;');
if(mode==='directMask'){
 patch('function candMaskAt(getCands, r, c) {\n  const cands = getCands(r, c);','function candMaskAt(getCands, r, c) {\n  if (getCands.maskAt !== undefined) return getCands.maskAt(r,c);\n  const cands = getCands(r, c);');
 patch('  function markTrue(r, c, d) {','  getCands.maskAt = (r,c) => initialized ? cellMask[r][c] : candidatesAt(g,r,c).mask;\n  function markTrue(r, c, d) {');
 patch('        if (!baseCache.has(k)) baseCache.set(k, getCandsBase(r, c));\n        const base = baseCache.get(k);\n        let baseMask = 0;\n        for (const d of base) baseMask |= 1 << (d - 1);','        if (!baseCache.has(k)) baseCache.set(k, candMaskAt(getCandsBase,r,c));\n        const baseMask = baseCache.get(k);');
 patch('  function getCandsFromMasks(grid, masks) {\n    return (r, c) => {','  function getCandsFromMasks(grid, masks) {\n    const get = (r, c) => {');
 patch('      out.mask = mask;\n      return out;\n    };\n  }\n\n  function tracePuzzle','      out.mask = mask;\n      return out;\n    };\n    get.maskAt = (r,c) => grid[r][c] ? 0 : (masks[r*9+c] & 0x1ff);\n    return get;\n  }\n\n  function tracePuzzle');
}
const context=vm.createContext({console,setTimeout,clearTimeout,setInterval,clearInterval,performance,Date,Math,JSON,Object,Array,Set,Map,WeakSet,Number,String,Boolean,RegExp});
vm.runInContext(src,context,{filename:'patched-oracle.js',timeout:30000});
const oracle=context.__SUDOKU_WASM_MIGRATION_TEST_HOOKS__, puzzle='000000012000000003002300400001800005060070800000009000008500000900040500470006000';
const given=Array.from({length:9},(_,r)=>Array.from(puzzle.slice(r*9,r*9+9),Number));
const grid=given.map(r=>r.slice());let masks=Array.from(oracle.candidateMasksForGrid(grid));
let counts=0,peak=0,elim=0,fill=0,phase=false,t0=performance.now();const trace=[];
while(grid.flat().includes(0)){
 if(!phase&&masks.every((m,i)=>grid[i/9|0][i%9]||(m&&(m&(m-1))===0))) phase=true;
 let f,calls=0,i,d,k;
 if(!phase){const r=oracle.findDynamicNishioFromMasks(grid,masks,6790);f=r.finding;calls=r.budgetCalls;if(!f)throw Error('stall');counts+=calls;peak=Math.max(calls,peak);const a=f.eliminations[0];i=a.r*9+a.c;d=a.digit;masks[i]&=~(1<<(d-1));k='E';elim++;}
 else {f=oracle.findTechniqueFromMasks('nakedSingle',grid,masks,given,null);if(!f)throw Error('stall');i=f.r*9+f.c;d=f.digit;grid[f.r][f.c]=d;const raw=oracle.candidateMasksForGrid(grid);masks=masks.map((a,j)=>a&raw[j]);k='F';fill++;}
 trace.push([trace.length+1,k,i,d,calls,grid.flat(),masks.slice()]);
}
const seconds=(performance.now()-t0)/1000;
const result=trace.map(t=>[...t.slice(0,5),t[5].join(''),t[6].join(',')].join('\t')).join('\n')+'\n';
const reference=readFileSync(new URL('../verification/canonical.tsv',base),'utf8');
if(result!==reference)throw Error('trace mismatch');
writeFileSync(new URL(mode+'.tsv',import.meta.url),result);
console.log(JSON.stringify({mode,seconds,elim,fill,counts,peak,traceMatch:true}));
