#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
wasm="$(realpath "${1:-"$root/../sudoku_wasm.wasm"}")"
out="${2:-$(mktemp -d)}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
objdump="${WASM_OBJDUMP:-wasm-objdump}"
wasm2wat="${WASM2WAT:-wasm2wat}"
printf '%s  %s\n' d4487820c51bb72f85d82ee08e0d7afcc1eba43da4ea3fd3c4b6aec2f2b2dba0 "$wasm" | sha256sum -c -
"$objdump" -dx "$wasm" > "$out/full.objdump.txt"
"$wasm2wat" --generate-names "$wasm" -o "$out/full.wat"
python3 "$root/tools/index_objdump.py" "$out/full.objdump.txt" "$out" --slice 356 808 811 1039 1047 1057 1131 1132 1134 1212 1215 1420 1714 1984 2106 2110 2113 2160
python3 "$root/tools/instrument.py" "$wasm" "$out/trace.wasm" --sites "$root/evidence/selected-sites.tsv"
node "$root/tools/probe.cjs" abi "$wasm" > "$out/abi.json"
node "$root/tools/probe.cjs" catalog "$out/trace.wasm" > "$out/catalog.json"
for fixture in "$root"/fixtures/*.json; do
  name="$(basename "$fixture" .json)"
  node "$root/tools/probe.cjs" fixture "$wasm" "$fixture" > "$out/$name-native.json"
  node "$root/tools/probe.cjs" fixture "$out/trace.wasm" "$fixture" > "$out/$name-traced.json"
done
for fixture in "$root"/fixtures/mainline/*.json; do
  name="$(basename "$fixture" .json)"
  puzzle="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["givens"])' "$fixture")"
  node "$root/tools/probe.cjs" first "$wasm" "$puzzle" > "$out/first-$name-native.json"
  node "$root/tools/probe.cjs" first "$out/trace.wasm" "$puzzle" > "$out/first-$name-traced.json"
done
python3 - "$out" <<'PY'
from pathlib import Path
import json,sys
root=Path(sys.argv[1])
for native in sorted(root.glob('*-native.json')):
    a=json.loads(native.read_text())
    b=json.loads(native.with_name(native.name.replace('-native','-traced')).read_text())
    if 'found' in a:
        assert a['solution']==b['solution']
        assert [x['result'] for x in a['found']]==[x['result'] for x in b['found']],native
    else: assert a['result']==b['result'],native
    print(native.name,'result unchanged by instrumentation')
PY
python3 "$root/tools/check_witnesses.py" "$root"
printf 'Output: %s\n' "$out"
