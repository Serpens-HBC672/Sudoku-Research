"""Audit artifact coverage and summarize AllIn outcomes without treating errors as solves."""
import collections
import json
from pathlib import Path
import statistics
import sys
root=Path(sys.argv[1])
frozen=json.loads(Path(sys.argv[2]).read_text())
expected=set(frozen["ids"])
result_files=sorted(root.glob("result-*.jsonl"))
control_files=sorted(root.glob("control-*.jsonl"))
assert len(result_files)==800 and len(control_files)==200,(len(result_files),len(control_files))
rows={}
for path in result_files:
    for line in path.read_text().splitlines():
        data=json.loads(line);id=data["id"]
        assert id not in rows,("duplicate",id)
        rows[id]=data
assert rows.keys()==expected and len(rows)==14944
controls=[json.loads(p.read_text()) for p in control_files]
assert all(r["status"]=="solved" and len(r["steps"])==51 and not r["audit_errors"] and not r.get("accepted_wrong") for r in controls)
assert all(r.get("version")=="3.4.2.0" for r in controls)
def stats(ids):
    rs=[rows[id] for id in ids]
    counts=collections.Counter(r["status"] for r in rs)
    lens=[len(r["steps"]) for r in rs]
    wall=[r["wall_ms"] for r in rs if "wall_ms" in r]
    return {"puzzles":len(rs),"status":dict(counts),"zero_steps":sum(n==0 for n in lens),
            "zero_step_giveup":sum(r["status"]=="giveup" and not r["steps"] for r in rs),
            "steps":sum(lens),"max_steps":max(lens),"median_wall_ms":statistics.median(wall) if wall else None,
            "mean_wall_ms":statistics.mean(wall) if wall else None}
summary={"coverage":len(rows),"all":stats(expected),"groups":[stats(g) for g in frozen["groups"]],
    "techniques":dict(collections.Counter(s["technique"] for r in rows.values() for s in r["steps"])),
    "wrong_steps":dict(collections.Counter(r["wrong"]["technique"] for r in rows.values() if r.get("wrong") and r.get("wrong_independent"))),
    "wrong_candidate_actions":sum(len(r.get("wrong_independent",[])) for r in rows.values()),
    "controls_passed":len(controls),"audit_error_ids":[r["id"] for r in rows.values() if r["audit_errors"] or r["status"] in ("infrastructure_error","harness_error","audit_error")]}
(root/"summary.json").write_text(json.dumps(summary,indent=2,sort_keys=True))
print(json.dumps(summary,indent=2))
assert not summary["audit_error_ids"],"infrastructure/trace audit errors; see preserved results"
