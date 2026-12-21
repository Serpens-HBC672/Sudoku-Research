"""Pinned single-CPU mirrored order: C, baseline, Rust then Rust, baseline, C."""
import argparse
import csv
import os
import statistics
import subprocess
import sys

p = argparse.ArgumentParser()
for arg in ("corpus", "cpp", "baseline", "optimized"):
    p.add_argument(arg)
p.add_argument("--cpu", type=int, required=True)
p.add_argument("--rounds", type=int, default=12)
p.add_argument("--repeats", type=int, default=20)
p.add_argument("--dataset", action="append", choices=("project57","forum943","combined1000"),
               help="repeat only the specified group(s); default is all three")
p.add_argument("--max-ratio", type=float, help="optional per-group median wall time limit")
a = p.parse_args()
failures = []
if a.rounds < 6 or a.rounds % 6 != 0 or a.repeats < 1:
    p.error("rounds must be a positive multiple of six; repeats must be positive")
os.sched_setaffinity(0, {a.cpu})
w = csv.writer(sys.stdout)
w.writerow(("dataset", "round", "cpp_ms", "baseline_ms", "optimized_ms", "optimized_over_cpp"))
for dataset, start, count in [("project57", 0, 57), ("forum943", 57, 943), ("combined1000", 0, 1000)]:
    if a.dataset and dataset not in a.dataset:
        continue
    values = [[], [], []]
    executables = (a.cpp, a.baseline, a.optimized)
    def run(exe, repeats):
        n, ck, ms = subprocess.check_output(
            [exe, a.corpus, str(start), str(count), str(repeats)], text=True).split()
        if int(n) != count or int(ck) != count * repeats:
            raise ValueError(f"{dataset}: count/unique checksum mismatch")
        return float(ms)
    for exe in executables:
        run(exe, 2)
    # Forward and reverse orders, rotated so all implementations are equally
    # often first, middle and last. All children inherit the same affinity.
    orders = ((0,1,2),(2,1,0),(1,2,0),(0,2,1),(2,0,1),(1,0,2))
    for r in range(a.rounds):
        for i in orders[r % len(orders)]:
            values[i].append(run(executables[i], a.repeats))
        c, b, s = (v[-1] for v in values)
        w.writerow((dataset, r+1, c, b, s, s/c))
        sys.stdout.flush()
    c, b, s = map(statistics.median, values)
    w.writerow((dataset, "median", c, b, s, s/c))
    sys.stdout.flush()
    if a.max_ratio is not None and s/c > a.max_ratio:
        failures.append(f"{dataset}: {s/c:.4f} > {a.max_ratio:.4f}")
if failures:
    sys.exit("; ".join(failures))
