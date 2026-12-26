"""Re-create the four intermediate experimental variants from the base file."""
from pathlib import Path
import hashlib,json,subprocess
root=Path(__file__).resolve().parent
hashes=json.loads((root/'variant-hashes.json').read_text())
for name,sha in hashes.items():
    path=root/(name+'.mjs')
    if not path.exists():
        subprocess.run(["patch","--batch","--silent","-o",str(path),str(root/'optimized.mjs'),str(root/'patches'/(name+'.patch'))],check=True)
    assert hashlib.sha256(path.read_bytes()).hexdigest()==sha,(name,'hash mismatch')
    print(name,sha)
