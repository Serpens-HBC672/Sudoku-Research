// GPL-3.0-only; adapter for the original EGTB worker.
// Original Emscripten module still owns EGTB data/probes; AIPlayer search is Rust.
// EGTBX256/v1: exact-key, sorted 32 MiB combined table budget, no fingerprint collisions.
function createEgtb256Extension(bytes){
  if(!bytes)return null;
  const dv=new DataView(bytes),magic='EGTBX256';
  if(bytes.byteLength<16 || Array.from(new Uint8Array(bytes,0,8),v=>String.fromCharCode(v)).join('')!==magic || dv.getUint32(8,true)!==1)throw Error('Invalid EGTB extension header');
  const n=dv.getUint32(12,true);
  if(!n||16+6*n!==bytes.byteLength||bytes.byteLength+2806535>32*1024*1024)throw Error('Invalid EGTB extension size');
  if(new Uint8Array(new Uint16Array([1]).buffer)[0]!==1)throw Error('EGTB extension requires little endian');
  const keys=new Uint32Array(bytes,16,n),rates=new Uint16Array(bytes,16+4*n,n);
  for(let i=1;i<n;i++)if(keys[i]<=keys[i-1])throw Error('EGTB extension keys not strictly increasing');
  function key(board){
    board=BigInt.asUintN(64,board);
    if((board&0xfff0fffn)!==0xfff0fffn)return -1;
    let k=0,m=1;
    for(const offset of [12,28,32,36,40,44,48,52,56,60]){
      const rank=Number((board>>BigInt(offset))&15n);
      if(rank>=8)return -1;
      k+=rank*m;m*=9;
    }
    return k||-1;
  }
  function find(board){
    const k=key(board);if(k<0)return 0;
    let lo=0,hi=n;
    while(lo<hi){const mid=(lo+hi)>>>1;if(keys[mid]<k)lo=mid+1;else hi=mid;}
    return lo<n&&keys[lo]===k?Math.fround(rates[lo]/65535):0;
  }
  return {count:n,find};
}
async function installRustEgtb(original, bytes, extensionBytes) {
  const extension=createEgtb256Extension(extensionBytes);
  const {instance}=await WebAssembly.instantiate(bytes, {env:{clock_ms:()=>operationWasmClock(()=>performance.now())}});
  const e=instance.exports;
  // The UI owns a single AIPlayer at a time; state is isolated in its worker.
  class RustAIPlayer {
    constructor(board) { this._board=board; this._prune=0;this._do_check=0;e.egtb_init(board); }
    get board(){return this._board} set board(b){this.reset_board(b)}
    get prune(){return this._prune} set prune(x){this._prune=x;e.egtb_prune(x)}
    get do_check(){return this._do_check} set do_check(x){this._do_check=x;e.egtb_do_check(x)}
    get stop_search(){return !!e.egtb_stopped()} set stop_search(v){e.egtb_stop(v?1:0)}
    get best_operation(){return e.egtb_best()}
    get scores(){return [0,1,2,3].map(d=>e.egtb_score(d))}
    get node(){return e.egtb_nodes()}
    get dead_score(){return e.egtb_dead()}
    reset_board(board){this._board=board;e.egtb_board(board)}
    clear_cache(){e.egtb_clear()}
    start_search(depth,timeout){e.egtb_start(depth,timeout)}
    evaluate(board){return e.egtb_evaluate(board)}
    delete(){} // Next constructor resets the single-worker state.
  }
  const originalProbe=original.find_best_egtb_move.bind(original);
  const moveBoard=original.move_board.bind(original);
  // Preserve every original table decision. Use the independently generated, full-probability
  // L3f-256 subset only when the original table has no positive direction.
  function probe(board,tableType){
    const old=originalProbe(board,tableType);
    if(!extension||tableType!==256||Array.from(old).some(v=>v>0))return old;
    const rates=[0,0,0,0],root=BigInt.asUintN(64,board);
    for(let d=1;d<=4;d++){
      const next=BigInt.asUintN(64,moveBoard(root,d));
      if(next!==root)rates[d-1]=extension.find(next);
    }
    return rates;
  }
  return {AIPlayer:RustAIPlayer,move_board:moveBoard,find_best_egtb_move:probe,
          extensionCount:extension?.count||0,
          resolve_32768_doubles:original.resolve_32768_doubles?.bind(original)};
}
