"""Emit one-based Set 4 records for exact-cover verification or manual study."""
import argparse
import csv
import hashlib
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("ids", nargs="*", type=int)
p.add_argument("--all", action="store_true", help="every paired record")
p.add_argument("--shared", action="store_true", help="all three engines stopped at zero")
p.add_argument("--rejected", action="store_true", help="SS reported WrongStep")
p.add_argument("--seven", action="store_true")
p.add_argument("--answers", help="append verified solutions from verify.c output")
args = p.parse_args()
ids = set(args.ids)
with open("data/paired.csv") as f:
    for row in csv.DictReader(f):
        if (args.all or (args.shared and row["ss_status"]=="giveup" and
             row["rust_steps"]==row["hd_steps"]==row["ss_steps"]=="0")
            or (args.rejected and row["ss_status"]=="wrong_step")
            or (args.seven and row["reveals"]=="7")):
            ids.add(int(row["id"]))
if not ids:
    p.error("Pass record numbers or a selection flag")
solutions = {}
if args.answers:
    with open(args.answers) as f:
        for line in f:
            i,n,s = line.split()
            assert n=="1" and len(s)==81 and '0' not in s
            solutions[int(i)] = s
digest = hashlib.sha256()
found = {}
count = 0
for path in sorted(Path("../../assets/tdoku/data").glob("puzzles4_*/part-*")):
    raw = path.read_bytes()
    digest.update(raw)
    for line in raw.splitlines():
        if not line or line.startswith(b"#"):
            continue
        count += 1
        if count in ids:
            found[count] = line.decode().replace(".", "0")
assert count==2086546 and ids==found.keys()
assert digest.hexdigest()=="f8a98d5dff6ca4c61a9a5b7483b876c6f2a33f0c944e0f03b220c9a98b107230"
for i,t in found.items():
    if args.answers:
        assert all(v in ("0",s) for v,s in zip(t,solutions[i]))
        print(i,t,solutions[i])
    else:
        print(i,t)
