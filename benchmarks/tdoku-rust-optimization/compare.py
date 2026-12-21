"""Linux single-CPU, alternating paired timing driver; filenames are command arguments."""
import argparse
import csv
import os
import statistics
import subprocess
import sys

p = argparse.ArgumentParser()
for arg in ("corpus", "cpp", "rust"):
    p.add_argument(arg)
p.add_argument("--cpu", type=int, required=True)
p.add_argument("--rounds", type=int, default=8)
p.add_argument("--repeats", type=int, default=20)
a = p.parse_args()
if a.rounds < 2 or a.repeats < 1:
    p.error("need >= 2 rounds and >= 1 repetition")
os.sched_setaffinity(0, {a.cpu})
w = csv.writer(sys.stdout)
w.writerow(("dataset", "round", "cpp_ms", "rust_ms", "rust_over_cpp"))
for dataset, start, count in [("project57",0,57),("forum943",57,943),("combined1000",0,1000)]:
    values = [[], []]
    def run(exe, repeats):
        n, ck, ms = subprocess.check_output(
            [exe, a.corpus, str(start), str(count), str(repeats)], text=True).split()
        if int(n) != count or int(ck) != count*repeats:
            raise ValueError(f"{dataset}: count/unique checksum mismatch")
        return float(ms)
    for exe in (a.cpp, a.rust):
        run(exe, 2)
    for r in range(a.rounds):
        for i in ((0,1) if r%2==0 else (1,0)):
            values[i].append(run((a.cpp,a.rust)[i], a.repeats))
        c, s = (v[-1] for v in values)
        w.writerow((dataset,r+1,c,s,s/c))
    c, s = map(statistics.median, values)
    w.writerow((dataset,"median",c,s,s/c))
