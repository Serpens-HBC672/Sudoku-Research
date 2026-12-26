#!/usr/bin/env python3
"""Retrieve public pinned source and WASM binary; verify Git blob & SHA-256."""
import base64, hashlib, re
from pathlib import Path
from urllib.request import urlopen
root=Path(__file__).resolve().parent
commit="1338524a448dc6d6a3b6d662061b262bb806572e"
base=f"https://raw.githubusercontent.com/Serpens-HBC672/Sudoku-Research/{commit}/"
def acquire(path, expected=None, output=None):
    dst=root/(output or path)
    dst.parent.mkdir(parents=True,exist_ok=True)
    data=urlopen(base+path, timeout=60).read()
    if expected:
        git_hash=hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
        assert git_hash==expected,(path,git_hash)
    dst.write_bytes(data)
    return data
acquire("wasm-migration/oracle/sudoku.html","302b0bfc40b7c9dcec70ff69febf2179c8e9178f")
acquire("wasm-migration/tests/load-oracle.mjs","f01c13e753d6f85e1858f985c2e7f3d6c174e237")
acquire("wasm-migration/bridge/assembly-core.mjs","4e7974d6b7dac575439c1d255700d16c0a6129fc")
html=acquire("Sudoku%20v3.23.3-rc.3%20-%20WASM.html","57f1bab9113e7d15af3df862ab2402f44fbb74dd","ports/wasm/embedded.html")
wasm=next(data for match in re.finditer(rb"[A-Za-z0-9+/=]{10000,}",html) if (data:=base64.b64decode(match.group())).startswith(b"\0asm"))
assert hashlib.sha256(wasm).hexdigest()=="009d0805c461df9a49b7015b642fc9e8a6dd5f0503a957f4606639b39ccf6a1a"
dst=root/"wasm-migration/build/sudoku-techniques.wasm";dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(wasm)
print("Pinned JS, loader, bridge and embedded WASM restored.")
