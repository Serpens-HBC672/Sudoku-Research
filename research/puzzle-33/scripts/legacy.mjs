// Usage: node scripts/legacy.mjs /path/to/wasm-migration > /tmp/legacy.csv
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const root = process.argv[2];
for (const [path, expected] of [
  ['tests/load-oracle.mjs', 'f01c13e753d6f85e1858f985c2e7f3d6c174e237'],
  ['oracle/sudoku.html', '302b0bfc40b7c9dcec70ff69febf2179c8e9178f']
]) {
  const bytes = readFileSync(resolve(root, path));
  const hash = createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes);
  assert.equal(hash.digest('hex'), expected);
}
const { loadOracle } = await import(pathToFileURL(resolve(root, 'tests/load-oracle.mjs')));
const oracle = await loadOracle();
const grid = s => s.match(/.{9}/g).map(r => Array.from(r, Number));
const puzzle = grid('980760500004000070000003009600009000030080000007200050020000010005000407000100205');
const answer = '983761542264958371751423689648519723532687194197234856426375918315892467879146235';
const masks = oracle.candidateMasksForGrid(puzzle);
const args = [puzzle, masks, 8, 1, 9, true];
assert.equal(oracle.propagateStaticFromMasks(...args).contradiction, false);
const probe = oracle.propagateDynamicFromMasks(...args);
assert.equal(probe.result.contradiction, true);
assert.equal(probe.budgetCalls, 7);

// The original harness checks each step and can veto an Exocet against the answer.
const run = oracle.tracePuzzle(puzzle, grid(answer));
assert.ok(run.complete && !run.stalled && !run.soundnessProblem);
assert.equal(run.finalGrid, answer);
const label = ({r,c,digit}, op) => 'r'+(r+1)+'c'+(c+1)+op+digit;
console.log('step,technique,action,search_calls,winning_calls');
for (const { step, beforeGrid, beforeMasks, finding: f } of run.trace) {
  const action = f.actionType === 'fill' ? label(f, '=') :
    f.eliminations.map(e => label(e, '!=')).join(' ');
  let search = '', winning = '';
  if (f.technique === 'dynamicNishioChain') {
    const board = grid(beforeGrid);
    const result = oracle.findDynamicNishioFromMasks(board, beforeMasks);
    assert.equal(JSON.stringify(result.finding.eliminations), JSON.stringify(f.eliminations));
    const {r,c,digit} = f.eliminations[0];
    const single = oracle.propagateDynamicFromMasks(board, beforeMasks, r,c,digit,true);
    assert.ok(single.result.contradiction && !single.result.aborted);
    search = result.budgetCalls;
    winning = single.budgetCalls;
  }
  console.log([step+1, f.technique, action, search, winning].join(','));
}
