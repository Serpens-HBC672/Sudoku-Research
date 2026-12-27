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
    source = root / name
    if dataset == 4:
        data = b"".join(part.read_bytes() for part in sorted(source.glob("part-*")))
    else:
        data = source.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("dataset checksum mismatch")
    puzzles = [row.replace(".", "0") for row in data.decode().splitlines()
               if row and not row.startswith("#")]
    if dataset == 4 and len(puzzles) != 2086546:
        raise ValueError("unexpected dataset size")
    if len(set(puzzles)) != len(puzzles) or not 0 <= limit <= len(puzzles):
        raise ValueError("duplicate input or invalid sample size")
    ids = list(range(1, len(puzzles) + 1))
    random.Random(seed).shuffle(ids)
    ids = ids[:limit or len(ids)]
    jobs = min(jobs, len(ids))
    if not 1 <= jobs <= 200:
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
    seen = set()
    counts = Counter()
    times = []
    step_count = 0
    techniques = Counter()
    with (out / "traces.jsonl").open("w") as traces, \
            (out / "results.csv").open("w", newline="") as results, \
            (out / "stalled.csv").open("w", newline="") as stalled, \
            (out / "zero-step.csv").open("w", newline="") as zero:
        writers = []
        for shard in range(meta["jobs"]):
            expected = (folder / f"{shard}.txt").read_text().splitlines()
            with Path(f"parts/{shard}.jsonl").open() as rows:
                for line, source in zip(rows, expected, strict=True):
                    r = json.loads(line)
                    i, puzzle = r["id"], r["puzzle"]
                    trace = r["trace"]
                    steps = [j for j, k in enumerate(trace, 1) if k == "bruteForce"]
                    n = len(steps)
                    if (source != f"{i} {puzzle}" or i in seen or n != r["fallbacks"]
                            or steps != [v["step"] for v in r["reveals"]]
                            or (r["se"] == 1200) != bool(n)):
                        raise ValueError(f"invalid result {i}")
                    techniques.update(trace)
                    first = r["reveals"][0] if n else {}
                    row = dict(id=i, puzzle=puzzle, fallbacks=n, steps=len(trace),
                                      prefix=steps[0]-1 if n else len(trace),
                                      remaining=first.get("remaining", 0),
                                      candidates=first.get("candidates", 0),
                                      se=r["se"]/100, logical_se=r["logical_se"]/100,
                                      se_sum=r["se_sum"]/100, yzf_sum=r["yzf"], hodoku_sum=r["hodoku"], us=r["us"])
                    if not writers:
                        for stream in (results, stalled, zero):
                            writer = csv.DictWriter(stream, fieldnames=row.keys())
                            writer.writeheader()
                            writers.append(writer)
                    writers[0].writerow(row)
                    if n:
                        writers[1].writerow(row)
                        if not row["prefix"]:
                            writers[2].writerow(row)
                    seen.add(i)
                    counts[n] += 1
                    times.append(r["us"])
                    step_count += len(trace)
                    traces.write(line)
    if len(seen) != meta["size"]:
        raise ValueError("incomplete matrix")
    with (out / "techniques.csv").open("w", newline="") as f:
        csv.writer(f).writerows([("technique", "steps"), *techniques.most_common()])
    times.sort()
    meta.update(distribution=dict(sorted(counts.items())), total=techniques["bruteForce"],
                steps=step_count, median_us=statistics.median(times),
                p95_us=times[(95*len(times)-1)//100])
    (out / "verification.json").write_text(json.dumps(meta, indent=2))
    summary = (f"## Tdoku {meta['dataset']} · {meta['commit']}\n\n"
               f"Pure logic **{counts[0]}/{len(seen)}** ({counts[0]/len(seen):.2%})\n\n"
               f"Mean reveals {meta['total']/len(seen):.4f} · "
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
