"""Prepare deterministic inputs and check the complete matrix before publication."""
import csv
import hashlib
import json
import os
import random
import statistics
import sys
from collections import Counter
from pathlib import Path


def prepare(dataset, limit, seed, jobs):
    root = Path("assets/tdoku")
    digest, name = next(line.split(maxsplit=1)
                        for line in (root / "SHA256SUMS").read_text().splitlines()
                        if f"data/puzzles{dataset}_" in line)
    data = (root / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("dataset checksum mismatch")
    puzzles = [row.replace(".", "0") for row in data.decode().splitlines()
               if row and not row.startswith("#")]
    if len(set(puzzles)) != len(puzzles) or not 0 <= limit <= len(puzzles):
        raise ValueError("duplicate input or invalid sample size")
    ids = list(range(1, len(puzzles) + 1))
    random.Random(seed).shuffle(ids)
    ids = ids[:limit or len(ids)]
    jobs = min(jobs, len(ids))
    if not 1 <= jobs <= 20:
        raise ValueError("invalid job count")
    folder = Path("bundle")
    folder.mkdir(exist_ok=True)
    for index in range(jobs):
        (folder / f"{index}.txt").write_text("".join(
            f"{i} {puzzles[i-1]}\n" for i in ids[index::jobs]))
    meta = dict(dataset=dataset, sha256=digest, seed=seed, jobs=jobs,
                commit=os.getenv("GITHUB_SHA"), size=len(ids))
    (folder / "manifest.json").write_text(json.dumps(meta))
    print("matrix=" + json.dumps(list(range(jobs))))


def aggregate():
    folder = Path("bundle")
    meta = json.loads((folder / "manifest.json").read_text())
    out = Path("report")
    out.mkdir(exist_ok=True)
    results = {}
    techniques = Counter()
    with (out / "traces.jsonl").open("w") as traces:
        for shard in range(meta["jobs"]):
            expected = (folder / f"{shard}.txt").read_text().splitlines()
            with Path(f"parts/{shard}.jsonl").open() as rows:
                for line, source in zip(rows, expected, strict=True):
                    r = json.loads(line)
                    i, puzzle = r["id"], r["puzzle"]
                    trace = r["trace"]
                    steps = [j for j, k in enumerate(trace, 1) if k == "bruteForce"]
                    n = len(steps)
                    if (source != f"{i} {puzzle}" or i in results or n != r["fallbacks"]
                            or steps != [v["step"] for v in r["reveals"]]
                            or (r["se"] == 1200) != bool(n)):
                        raise ValueError(f"invalid result {i}")
                    techniques.update(trace)
                    first = r["reveals"][0] if n else {}
                    results[i] = dict(id=i, puzzle=puzzle, fallbacks=n, steps=len(trace),
                                      prefix=steps[0]-1 if n else len(trace),
                                      remaining=first.get("remaining", 0),
                                      candidates=first.get("candidates", 0),
                                      se=r["se"]/100, logical_se=r["logical_se"]/100,
                                      yzf_sum=r["yzf"], hodoku_sum=r["hodoku"], us=r["us"])
                    traces.write(line)
    if len(results) != meta["size"]:
        raise ValueError("incomplete matrix")
    rows = [results[i] for i in sorted(results)]
    for name, subset in [("results", rows), ("stalled", [r for r in rows if r["fallbacks"]]),
                         ("zero-step", [r for r in rows if r["fallbacks"] and not r["prefix"]])]:
        with (out / f"{name}.csv").open("w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=rows[0].keys())
            writer.writeheader()
            writer.writerows(subset)
    with (out / "techniques.csv").open("w", newline="") as f:
        csv.writer(f).writerows([("technique", "steps"), *techniques.most_common()])
    counts = Counter(r["fallbacks"] for r in rows)
    times = sorted(r["us"] for r in rows)
    meta.update(distribution=dict(sorted(counts.items())), total=techniques["bruteForce"],
                steps=sum(techniques.values()), median_us=statistics.median(times),
                p95_us=times[(95*len(times)-1)//100])
    (out / "verification.json").write_text(json.dumps(meta, indent=2))
    summary = (f"## Tdoku {meta['dataset']} · {meta['commit']}\n\n"
               f"Pure logic **{counts[0]}/{len(rows)}** ({counts[0]/len(rows):.2%})\n\n"
               f"Mean reveals {meta['total']/len(rows):.4f} · "
               f"Median {meta['median_us']/1000:.2f} ms · P95 {meta['p95_us']/1000:.2f} ms\n\n"
               "| Reveals | Puzzles |\n|---:|---:|\n" +
               "".join(f"| {n} | {counts[n]} |\n" for n in sorted(counts)))
    (out / "SUMMARY.md").write_text(summary)
    print(summary)


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        prepare(*map(int, sys.argv[2:]))
    elif sys.argv[1] == "aggregate":
        aggregate()
    else:
        raise SystemExit("expected prepare or aggregate")
