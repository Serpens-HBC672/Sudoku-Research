// node scripts/legacy.mjs WASM.html < answers.txt > legacy.csv
// answers.txt contains three lines of "id puzzle solution" from the independent verifier.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const html = readFileSync(process.argv[2]);
assert.equal(createHash('sha1').update('blob ' + html.length + '\0').update(html).digest('hex'),
  '57f1bab9113e7d15af3df862ab2402f44fbb74dd');
const source = [...html.toString().matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/gi)]
  .map(m => m[1]).find(s => s.includes('function candidatesAt'));
const binary = Buffer.from(source.match(/const base64 = "([A-Za-z0-9+/=]+)"/)[1], 'base64');
assert.equal(createHash('sha256').update(binary).digest('hex'),
  '009d0805c461df9a49b7015b642fc9e8a6dd5f0503a957f4606639b39ccf6a1a');
const cut = source.indexOf('/* ------------------------------ 事件绑定');
assert.ok(cut > 0);
const inputs = readFileSync(0, 'utf8').trim().split(/\r?\n/).map(s => s.split(/\s+/));
assert.deepEqual(inputs.map(t => +t[0]), [863443, 1336083, 1773319]);

// Use the archived engine and candidate tracker without modifying either.
// Only the stock run supplies a pre-selection validator.
function replay(puzzle, mode, stockAnswer) {
  const g = puzzle.match(/.{9}/g).map(s => Array.from(s, Number));
  const given = cloneGrid(g), tracker = makeEliminationTracker();
  const cand = (r,c) => trackedCandidatesAt(g,tracker,r,c);
  state.settings.showChainDetail = false;
  const order = mode === 'ablated' ?
    TECHNIQUE_CHAIN.filter(e => e.key !== 'dynamicNishioChain') :
    mode === 'explicit' ? [...TECHNIQUE_CHAIN] : undefined;
  if (mode === 'ablated' && order.length !== TECHNIQUE_CHAIN.length - 1) throw Error('bad ablation');
  const trace = [];
  let vetoes = 0;
  const check = mode === 'stock' ? f => {
    const ok = exocetFindingMatchesSolution(f,stockAnswer);
    if (!ok) vetoes++;
    return ok;
  } : undefined;
  while (g.some(row => row.includes(0))) {
    const f = findNextStep(g,cand,order,given,check);
    if (!f) break;
    if (trace.length >= 729) throw Error('no termination');
    const changes = f.actionType === 'fill' ? [f] : f.eliminations;
    const actions = changes.map(({r,c,digit}) => [9*r+c,digit]);
    for (const {r,c,digit} of changes) {
      if (!cand(r,c).includes(digit)) throw Error('inactive candidate');
      if (f.actionType === 'fill') g[r][c] = digit;
      else if (f.actionType === 'eliminate') tracker.markErased(r,c,digit);
      else throw Error('unknown action');
    }
    trace.push([f.technique, f.actionType, actions]);
  }
  return {trace,grid:g.flat().join(''),vetoes,stats:WASM_RUNTIME.stats};
}

console.log('id,mode,step,technique,action,changes');
for (const [id,puzzle,answer] of inputs) {
  let stock;
  for (const mode of ['stock','blind','explicit','ablated']) {
    const ctx = vm.createContext({console,atob,performance,setTimeout,clearTimeout,setInterval,clearInterval});
    vm.runInContext(source.slice(0,cut),ctx);
    const args = [puzzle,mode];
    if (mode === 'stock') args.push(answer.match(/.{9}/g).map(s => Array.from(s,Number)));
    const run = vm.runInContext('('+replay.toString()+')',ctx)(...args);
    const {trace,grid,stats,vetoes} = run;
    const solved = grid === answer;
    assert.equal(solved, mode !== 'ablated');
    assert.equal(vetoes,0);
    assert.equal(stats.backend,'wasm');
    assert.equal(stats.detailSearches,0);
    assert.equal(stats.searches,trace.length + Number(!solved));
    if (mode === 'stock') stock = JSON.stringify(trace);
    if (mode === 'blind' || mode === 'explicit') assert.equal(JSON.stringify(trace),stock);
    if (mode === 'ablated') assert.ok(!trace.some(t => t[0] === 'dynamicNishioChain'));
    for (const [n,[tech,action,changes]] of trace.entries()) {
      for (const [c,d] of changes) assert.equal(+answer[c] === d,action === 'fill');
      const cells = changes.map(([c,d]) => 'r'+(1+Math.floor(c/9))+'c'+(1+c%9)+'='+d);
      if (mode === 'blind' || mode === 'ablated') {
        console.log([id,mode,n+1,tech,action,cells.join(' ')].join(','));
      }
    }
    console.error(id,mode,solved?'solved':'stalled',trace.length,
      trace.filter(t=>t[0]==='dynamicNishioChain').length,'Nishio hits, vetoes',vetoes,stats.backend);
  }
}
