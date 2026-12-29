"""Isolate each puzzle, retain partial traces, independently audit every conclusion."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import time

HOUSES = [[9*r+c for c in range(9)] for r in range(9)] + [[9*r+c for r in range(9)] for c in range(9)] + [[9*(3*br+r)+3*bc+c for r in range(3) for c in range(3)] for br in range(3) for bc in range(3)]

def snapshot(encoded):
    if not isinstance(encoded, str) or len(encoded) != 243:
        raise ValueError("snapshot encoding")
    return [int(encoded[i:i+3], 16) for i in range(0,243,3)]

def validate_snapshot(encoded, solution):
    state = snapshot(encoded)
    if not all(1<=v<=521 and v!=512 for v in state): return "invalid candidate/filled code"
    for i, v in enumerate(state):
        d=int(solution[i])
        if v>512:
            if v!=512+d: return f"wrong value at {i}"
        elif not (v & (1<<(d-1))):
            return f"unique solution candidate missing at {i}"
    for house in HOUSES:
        fixed = [state[c]-512 for c in house if state[c]>512]
        if len(set(fixed))!=len(fixed): return "duplicate fixed digit"
        mask=sum(1<<(d-1) for d in fixed)
        if any(state[c]<=511 and state[c]&mask for c in house): return "candidate conflicts with fixed peer"
    return None

def bad_actions(actions, solution):
    bad = []
    for action in actions:
        c,d,t = action["cell"],action["digit"],action["type"]
        if not 0<=c<81 or not 1<=d<=9 or t not in ("Assignment","Elimination"):
            raise ValueError("invalid action encoding")
        if (t=="Assignment" and d!=int(solution[c])) or (t=="Elimination" and d==int(solution[c])):
            bad.append(action)
    return bad

def oracle(bin_path, id, puzzle):
    p = subprocess.run([str(bin_path/"verify")], input=f"{id} {puzzle}\n", text=True, capture_output=True, timeout=60, check=True)
    ii,c,solution=p.stdout.split()
    if int(ii)!=id or int(c)!=1 or len(solution)!=81 or any(i not in '123456789' for i in solution):
        raise ValueError("independent oracle did not establish unique solution")
    if any(p!='0' and p!=s for p,s in zip(puzzle,solution)):
        raise ValueError("oracle contradicts given")
    if any(set(solution[i] for i in h)!=set('123456789') for h in HOUSES):
        raise ValueError("oracle produced invalid board")
    return solution

def run(id,puzzle,bin_path,seconds,grace):
    row={"id":id,"puzzle":puzzle,"steps":[],"status":"infrastructure_error","audit_errors":[]}
    try:
        solution=oracle(bin_path,id,puzzle)
        row["solution"]=solution
    except Exception as e:
        row["audit_errors"].append("oracle: "+repr(e)); return row
    cmd=[os.environ.get("DOTNET_BIN","dotnet"),str(bin_path/"SSHarness.dll"),str(id),puzzle,str(seconds)]
    start=time.monotonic()
    try:
        proc=subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    except OSError as e:
        row["audit_errors"].append("launch: "+repr(e));return row
    hard=False
    try:
        raw,stderr=proc.communicate(timeout=seconds+grace)
    except subprocess.TimeoutExpired:
        hard=True
        proc.kill(); raw,stderr=proc.communicate()
    row["wall_ms"]=round(1000*(time.monotonic()-start))
    row["exit_code"]=proc.returncode
    if stderr:
        row["stderr"]=stderr.decode(errors="replace")[-4000:]
    errors=row["audit_errors"]
    events=[]
    lines=raw.splitlines()
    for i,line in enumerate(lines):
        try: events.append(json.loads(line))
        except (ValueError,UnicodeDecodeError):
            if hard and i==len(lines)-1 and not raw.endswith(b"\n"):
                row["truncated_last_event"]=True
            else: errors.append("unparseable stdout event")
    if not events or events[0].get("kind")!="start":
        if hard: row["status"]="hard_timeout"
        else: errors.append("missing start")
        return row
    first=events[0]
    row["version"]=first.get("version")
    row["searchers"]=len(first.get("searchers",[]))
    if first.get("id")!=id or first.get("puzzle")!=puzzle or first.get("version")!="3.4.2.0" or first.get("mode")!="AllIn":
        errors.append("start identity mismatch")
    if not first.get("searchers") or any("BruteForce" in n for n in first["searchers"]):
        errors.append("invalid searcher configuration")
    current=first["initial"];row["initial"]=current
    try:
        flag=validate_snapshot(current,solution)
        if flag: errors.append("initial: "+flag)
        values=snapshot(current)
        if any((g!='0' and values[i]!=512+int(g)) or (g=='0' and values[i]>512) for i,g in enumerate(puzzle)):
            errors.append("initial givens/state mismatch")
    except Exception as e:errors.append("initial: "+repr(e))
    accepted_wrong=[]; terminal=None
    for e in events[1:]:
        if e.get("kind")=="step":
            row["steps"].append(e)
            if terminal is not None or e.get("n")!=len(row["steps"]) or e.get("before")!=current:
                errors.append("noncontiguous trace")
            try:
                bad=bad_actions(e["conclusions"],solution)
                if bad: accepted_wrong.append({"step":e["n"],"technique":e["technique"],"conclusions":bad})
                flag=validate_snapshot(e["after"],solution)
                if flag: accepted_wrong.append({"step":e["n"],"technique":e["technique"],"snapshot_error":flag})
                a,b=snapshot(current),snapshot(e["after"])
                if a==b or any(x>512 and x!=y or x<=511 and y<=511 and y&~x for x,y in zip(a,b)):
                    errors.append("nonmonotone or empty accepted step")
            except Exception as ex:errors.append("step audit: "+repr(ex))
            current=e["after"]
        elif e.get("kind")=="end":
            if terminal is not None:errors.append("duplicate end")
            terminal=e
        else: errors.append("unknown event")
    row["accepted_wrong"]=accepted_wrong
    row["last_snapshot"]=current
    if terminal:
        row["ss_status"]=terminal["status"]
        row["elapsed_ms"]=terminal.get("elapsed_ms")
        if terminal["id"]!=id or terminal["steps"]!=len(row["steps"]) or terminal["final"]!=current:
            errors.append("terminal trace mismatch")
        row["failure"]=terminal.get("failure")
        row["message"]=terminal.get("error")
        row["wrong"]=terminal.get("wrong")
        if terminal["status"]=="wrong_step":
            try:
                wrong=terminal["wrong"]
                if wrong["before"]!=current: errors.append("wrong step snapshot mismatch")
                row["wrong_independent"]=bad_actions(wrong["conclusions"],solution)
                if not row["wrong_independent"]: errors.append("SS WrongStep not independently reproduced")
            except Exception as ex:errors.append("wrong step audit: "+repr(ex))
        if terminal["status"]=="solved" and current!="".join(f"{512+int(d):03x}" for d in solution):
            accepted_wrong.append({"snapshot_error":"claimed solution differs from unique solution"})
        row["status"]=terminal["status"]
    elif hard:
        row["status"]="hard_timeout"
    else:
        row["status"]="solver_crash" if proc.returncode else "infrastructure_error"
        if not proc.returncode:errors.append("missing end")
    if hard and terminal is not None:
        errors.append("end received but hard watchdog expired")
    if accepted_wrong: row["status"]="accepted_wrong"
    if errors: row["status"]="audit_error"
    return row

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("input",type=Path); ap.add_argument("bin",type=Path)
    ap.add_argument("--seconds",type=int,default=600);ap.add_argument("--grace",type=int,default=30)
    args=ap.parse_args(); bin_path=args.bin.resolve()
    for line in args.input.read_text().splitlines():
        id,puzzle=line.split()
        print("start",id,file=sys.stderr,flush=True)
        result=run(int(id),puzzle,bin_path,args.seconds,args.grace)
        print(json.dumps(result,separators=(",",":")),flush=True)
        print("end",id,result["status"],len(result["steps"]),file=sys.stderr,flush=True)
if __name__=="__main__":main()
