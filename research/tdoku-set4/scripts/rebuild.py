"""Rebuild the small tables from the four immutable Actions archives. Python 3.11+."""
import csv
import hashlib
import json
import re
import statistics
import sys
import zipfile
from collections import Counter
from pathlib import Path

if not __debug__:
    raise RuntimeError("Enable assertions")
out = Path('data')
sources = json.loads((out/'artifacts.json').read_text())
groups = json.loads(Path('../hdk4/samples.json').read_text())
main = set(sum(groups[:8], []))
extra = set(groups[8])
wanted = main | extra
assert (len(main),len(extra),len(wanted)) == (10000,5000,14944)


def archive(n):
    entry = sources[n]
    path = Path(sys.argv[1]) / (entry['name'] + '.zip')
    with path.open('rb') as f:
        assert 'sha256:' + hashlib.file_digest(f, 'sha256').hexdigest() == entry['digest']
    return zipfile.ZipFile(path)


def save(file, rows):
    with (out/file).open('w', newline='') as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator='\n')
        w.writeheader()
        w.writerows(rows)


def census(raw):
    meta = json.loads(raw.read('verification.json'))
    totals = [Counter() for _ in range(8)]
    metrics = 'us logical_se se_sum yzf hodoku'.split()
    samples = [{k: [] for k in metrics} for _ in totals]
    highest = {k: (-1,0) for k in metrics}
    records, counts, pre, complete, last = {}, Counter(), Counter(), Counter(), Counter()
    seen = bytearray(meta['size']+1)
    for r in map(json.loads,raw.open('traces.jsonl')):
        i,k,t = r['id'],r['fallbacks'],r['trace']
        assert i > 0 and not seen[i] and k == len(r['reveals']) == t.count('bruteForce')
        seen[i] = 1
        first = r['reveals'][0]['step'] - 1 if k else len(t)
        assert first == (t.index('bruteForce') if k else len(t))
        totals[k].update(n=1, steps=len(t), prefix=first, zero=int(first==0), us=r['us'])
        for key in metrics:
            samples[k][key].append(r[key])
            if not k:
                highest[key] = max(highest[key],(r[key],-i))
        counts.update(t)
        pre.update(t[:first])
        if not k:
            complete.update(t)
        if first and k:
            last[t[first-1]] += 1
        if i in wanted:
            assert i in groups[k] or (i in extra and i not in main)
            if i in extra:
                assert not first
            records[i] = r
    assert sum(seen) == meta['size'] and records.keys() == wanted
    assert sum(counts.values()) == meta['steps'] and counts['bruteForce'] == meta['total']
    assert counts == Counter({k:int(n) for k,n in list(csv.reader(raw.read('techniques.csv').decode().splitlines()))[1:]})
    result = []
    for k,c in enumerate(totals):
        assert c['n'] == meta['distribution'][str(k)]
        row = dict(reveals=k,**c)
        for key,seq in samples[k].items():
            seq.sort()
            row[key+'_median'] = statistics.median(seq)
            row[key+'_p95'] = seq[(len(seq)*95-1)//100]
            row[key+'_max'] = seq[-1]
        result.append(row)
    save('census.csv',result)
    save('techniques.csv',[dict(technique=k,all_steps=n,before_first_reveal=pre[k],
         zero_reveal_runs=complete[k],immediately_before_first_reveal=last[k])
         for k,n in counts.most_common()])
    meta['zero_reveal_maxima'] = {k:dict(value=v,example_id=-i) for k,(v,i) in highest.items()}
    (out/'rust.json').write_text(json.dumps(meta,indent=2)+'\n')
    return records


def hodoku(raw):
    results, warnings = {}, Counter()
    for path in raw.namelist():
        if path.endswith('.csv'):
            for line in raw.open(path):
                i,end,us,trace = line.decode().rstrip().split(',')
                assert int(i) not in results and end == 'giveup'
                results[int(i)] = (int(us),trace)
        if path.endswith('.log'):
            for line in raw.open(path):
                if line.startswith(b'start '):
                    current = int(line.split()[1])
                if b'WARNING:' in line:
                    warnings[current] += 1
    assert results.keys() == wanted
    return results,warnings


def decode(encoded):
    assert len(encoded)==243
    return [int(encoded[j:j+3],16) for j in range(0,243,3)]


def relation(a,b):
    """Both are 81 packed cells. Compare masks only on a common grid."""
    if any(x!=y and max(x,y)>511 for x,y in zip(a,b)):
        return 'different_grid'
    if a==b:
        return 'equal'
    if all(x&y==x for x,y in zip(a,b)):
        return 'rust'
    if all(x&y==y for x,y in zip(a,b)):
        return 'other'
    return 'mixed'


def paired(records):
    a,w = hodoku(archive(1))
    b,v = hodoku(archive(2))
    assert w == v and all(a[i][1]==b[i][1] for i in wanted)
    ss = archive(0)
    summary = json.loads(ss.read('summary.json'))
    assert summary['controls_passed']==200 and not summary['audit_error_ids']
    flags = set(summary['wrong_steps'])
    results, rejects = {}, []
    for path in sorted(ss.namelist()):
        if not re.fullmatch(r'result-\d+-\d+\.jsonl',path):
            continue
        for s in map(json.loads,ss.open(path)):
            i = s['id']
            r = records[i]
            assert i not in results and r['puzzle']==s['puzzle'] and s['version']=='3.4.2.0'
            assert not s.get('accepted_wrong') and not s['audit_errors']
            sol = [int(ch) for ch in s['solution']]
            target = [512+d for d in sol]
            first = r['reveals'][0] if r['fallbacks'] else None
            rust = [512+int(d) if d!='0' else m for d,m in zip(first['grid'],first['masks'])] if first else target
            h = decode(s['initial'])
            hd = []
            for step in a[i][1].split():
                key,snapshot = step.split(':')
                hd.append(key)
                nxt = decode(snapshot)
                assert key not in ('INCOMPLETE','GIVE_UP','BRUTE_FORCE') and nxt != h
                for x,y,d in zip(h,nxt,sol):
                    assert (y == 512+d if y>511 else bool(y & (1<<(d-1))))
                    assert (x==y if x>511 else y>511 or x&y==y)
                h = nxt
            status = s['status']
            st = [step['technique'] for step in s['steps']]
            used = [j for j,t in enumerate(st,1) if t in flags]
            final = decode(s['last_snapshot'])
            if status=='solved':
                assert final==target
            if status=='wrong_step':
                wrong = s['wrong']
                assert wrong['before']==s['last_snapshot'] and s['wrong_independent']
                bad = []
                for action in s['wrong_independent']:
                    c,d = action['cell'],action['digit']
                    assert action in wrong['conclusions'] and action['type']=='Elimination'
                    assert d==sol[c] and final[c]<512 and final[c]&(1<<(d-1))
                    bad.append(f'r{c//9+1}c{c%9+1}={d}')
                assert len(set(bad))==len(bad)
                rejects.append(dict(id=i,step=len(st)+1,technique=wrong['technique'],
                                    conflicts=' '.join(bad),before=wrong['before']))
            results[i] = dict(id=i,main=int(i in main),zero_sample=int(i in extra),reveals=r['fallbacks'],
                rust_steps=first['step']-1 if first else len(r['trace']),rust_us=r['us'],
                hd_steps=len(hd),hd230_us=a[i][0],hd260_us=b[i][0],hd_warnings=w[i],
                hd_relation=relation(rust,h),hd_first=hd[0] if hd else '',
                ss_status=status,ss_steps=len(st),ss_wall_ms=s['wall_ms'],ss_internal_ms=s.get('elapsed_ms'),
                ss_relation=relation(rust,final) if status in ('solved','giveup') else '',
                ss_first=st[0] if st else '',ss_flags=' '.join(sorted(set(st)&flags)),
                flag_steps=len(used),first_flag=used[0] if used else 0)
    assert results.keys()==wanted
    assert Counter(x['ss_status'] for x in results.values())==summary['all']['status']
    assert sum(x['ss_steps'] for x in results.values())==summary['all']['steps']
    assert Counter(x['technique'] for x in rejects)==summary['wrong_steps']
    assert sum(len(x['conflicts'].split()) for x in rejects)==summary['wrong_candidate_actions']
    save('paired.csv',[results[i] for i in sorted(results)])
    save('rejected.csv',sorted(rejects,key=lambda x:x['id']))


if __name__=='__main__':
    paired(census(archive(3)))
