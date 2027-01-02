// GPL-3.0-only; adapter for the original EGTB worker.
// Original Emscripten module still owns EGTB data/probes; AIPlayer search is Rust.
async function installRustEgtb(original, bytes) {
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
  return {AIPlayer:RustAIPlayer,move_board:original.move_board.bind(original),
          find_best_egtb_move:original.find_best_egtb_move.bind(original),
          resolve_32768_doubles:original.resolve_32768_doubles?.bind(original)};
}
