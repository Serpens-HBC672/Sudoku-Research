"""Recompute the study from the archived records. Python 3.10+, no -O."""
import csv
import gzip
import json
import statistics
from collections import Counter
from hashlib import sha256
from pathlib import Path

if not __debug__:
    raise RuntimeError("Run without -O so all audit assertions execute")
ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / 'data'
HASH = {5: '3d07322b6eeff9e8fa56d4fbf6190d69e0c8919b1a96adbb6abd1903e2b47ff8',
        6: '45d0afc5892d6797621d7c00f518df8f1483eceb921416984b8687e16128eb06'}


def dataset(n):
    raw = next((ROOT.parents[1]/'assets/tdoku/data').glob(f'puzzles{n}_*')).read_bytes()
    assert sha256(raw).hexdigest() == HASH[n]
    grids = [s.replace('.', '0') for s in raw.decode().splitlines() if s and not s.startswith('#')]
    assert len(set(grids)) == len(grids)
    return dict(enumerate(grids, 1))


def table(name):
    with (DATA / (name+'.tsv')).open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    result = {int(r['id']): r for r in rows}
    assert len(result) == len(rows)
    return result


def export(name, header, rows):
    with (DATA / (name+'.csv')).open('w') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(header.split())
        writer.writerows(rows)


def rust(n):
    grids = dataset(n)
    with (DATA/'local-prefix.csv').open() as f:
        local = {int(row['id']): row for row in csv.DictReader(f) if int(row['dataset'])==n}
    seen, selected, times, summary = set(), {}, [], []
    dist, phases, runs, steps, reach, prefix, pure = (Counter() for _ in range(7))
    with gzip.open(DATA/f'rust{n}.jsonl.gz') as f:
        for t in map(json.loads, f):
            i, a, v = t['id'], t['trace'], t['reveals']
            assert i not in seen
            seen.add(i)
            p = grids[i]
            positions = [j for j, k in enumerate(a, 1) if k == 'bruteForce']
            assert positions == [x['step'] for x in v]
            assert len(v) == t['fallbacks'] and (t['se'] == 1200) == bool(v)
            for x in v:
                assert x['remaining'] == x['grid'].count('0')
                assert x['candidates'] == sum(m.bit_count() for m,d in zip(x['masks'],x['grid'],strict=True) if d=='0')
            before = positions[0]-1 if v else len(a)
            if n==6 or len(v)>=3:
                row = local.pop(i)
                if v:
                    g, masks = v[0]['grid'], v[0]['masks']
                else:
                    # Pure completions have no reveal snapshot. Check their trace separately.
                    g, masks = '', []
                payload = '|'.join([g, ' '.join(map(str,masks)), ' '.join(a[:before])])
                assert sha256(payload.encode()).hexdigest()==row['prefix_sha256']
            if not v:
                phase = 'pure'
                pure.update(set(a))
            else:
                phase = 'zero' if not before else 'elimination' if v[0]['grid']==p else 'filled'
            phases[phase] += 1
            dist[len(v)] += 1
            times.append(t['us'])
            steps.update(a)
            reach.update(set(a))
            prefix.update(set(a[:before]))
            runs[max((len(s) for s in ''.join('1' if k=='bruteForce' else ' ' for k in a).split()),default=0)] += 1
            if len(v) >= 3:
                selected[i] = t
            summary.append((i,len(v),len(a),before,phase,t['us']))
    assert seen == grids.keys() and not local
    print(n, dist, phases, runs, steps.total(), steps['bruteForce'], len(steps)-1)
    print('microseconds:', sum(times), statistics.median(times), sorted(times)[(95*len(times)-1)//100])
    if n == 5:
        export('paths','id reveals steps prefix phase us',sorted(summary))
        export('techniques','key steps puzzles before_first_reveal pure_puzzles',
               [(k,steps[k],reach[k],prefix[k],pure[k]) for k in sorted(steps)])
    return selected


def initial(p):
    def peers(i,j):
        return i//9==j//9 or i%9==j%9 or (i//27,i%9//3)==(j//27,j%9//3)
    return [sum(1 << (d-1) for d in range(1,10)
                if all(not peers(i,j) for j,a in enumerate(p) if int(a)==d))
            if v=='0' else 0 for i,v in enumerate(p)]


def check_state(g, m, answer):
    assert len(g)==len(m)==len(answer)==81
    for d, mask, a in zip(g,m,answer):
        assert (mask & (1 << (int(a)-1))) if d=='0' else d==a


def coord(c):
    return f"r{c['cell']//9+1}c{c['cell']%9+1}<>{c['digit']}"


def rejected(ss, grids):
    errors, cases, counts, prior, proposed = [], set(), Counter(), 0, 0
    for line, t in enumerate(map(json.loads,(DATA/'rejections.jsonl').read_text().splitlines()),1):
        i = int(t['id'])
        s, w = ss[i], t['wrong']
        assert i not in cases and t['solution']==s['unique_solution']
        cases.add(i)
        assert t['puzzle']==grids[i]==w['grid']
        m = initial(grids[i])
        assert [x['code'] for x in t['applied']]==s['ss_accepted_techniques'].split(';')
        for step in t['applied']:
            for c in step['conclusions']:
                k, bit = c['cell'], 1 << (c['digit']-1)
                assert c['kind']=='Elimination' and m[k]&bit
                m[k] ^= bit
                prior += 1
        assert m==w['masks']
        check_state(w['grid'],m,t['solution'])
        code = w['step']['code']
        assert code==s['ss_wrong_technique']
        bad = []
        for c in w['step']['conclusions']:
            proposed += 1
            assert c['kind']=='Elimination' and m[c['cell']] & (1 << (c['digit']-1))
            if int(t['solution'][c['cell']])==c['digit']:
                bad.append(c)
        assert bad and bad==t['wrong_verified']
        counts[code] += len(bad)
        errors.append((i,code,len(t['applied'])+1,' '.join(map(coord,bad)),line))
    assert cases=={i for i,t in ss.items() if t['ss_outcome']=='WrongStep'}
    print('rejections',len(cases),prior,proposed,counts)
    export('rejected-index','id technique rejected_step false_eliminations jsonl_line',errors)


def compare():
    rust(6)
    selected, grids = rust(5), dataset(5)
    ss, default, expanded = map(table,['studio','hodoku-default','hodoku-expanded'])
    assert selected.keys()==ss.keys()==default.keys()==expanded.keys()
    rejected(ss,grids)
    rows, outcomes, returned, openings = [], Counter(), Counter(), Counter()
    for i,s in sorted(ss.items()):
        r = selected[i]
        v = r['reveals'][0]
        answer = s['unique_solution']
        for state in r['reveals']:
            check_state(state['grid'],state['masks'],answer)
        outcome = s['ss_outcome']
        outcomes[r['fallbacks'],outcome] += 1
        a = s['ss_accepted_techniques'].split(';') if s['ss_accepted_techniques'] else []
        if outcome=='HardTimeout':
            assert not a and s['ss_accepted_steps']=='NA'
        else:
            assert len(a)==int(s['ss_accepted_steps'])
            returned[outcome] += len(a)
        hd = []
        for mode in (default,expanded):
            h = mode[i]
            assert h['end']=='giveup' and h['hd_grid']==grids[i]
            m = list(map(int,h['hd_masks'].split()))
            check_state(h['hd_grid'],m,answer)
            # Filled cells have singleton domains for comparison.
            m = [mask if d=="0" else 1 << (int(d)-1) for d,mask in zip(h["hd_grid"],m)]
            left = [mask if d=='0' else 1 << (int(d)-1) for d,mask in zip(v['grid'],v['masks'])]
            less = any(y & ~x for x,y in zip(left,m))
            more = any(x & ~y for x,y in zip(left,m))
            relation = ('mixed' if more else 'rust') if less else ('hd' if more else 'equal')
            hd.extend([len(h['hd_trace'].split()),relation])
        if v['step']==1 and hd[0]==hd[2]==0:
            openings[outcome,len(a)==0] += 1
        rows.append((i,r['fallbacks'],v['step']-1,v['remaining'],v['candidates'],*hd,
                     outcome,s['ss_accepted_steps'],s['ss_wrong_technique']))
    export('comparison','id reveals rust_prefix rust_empty rust_candidates hd_steps default_relation expanded_steps expanded_relation ss_outcome ss_steps ss_rejected',rows)
    shared = [row[0] for row in rows if row[2]==row[5]==row[7]==0
              and row[9]=='AnalyzerGiveUp' and row[10]=='0']
    assert len(shared)==56
    export('shared-zero','id',[(i,) for i in shared])
    assert len(rows)==721 and sum(returned.values())==4233
    assert all(selected[int(t['id'])]['fallbacks']==t['rust_fallbacks']
               for t in map(json.loads,(DATA/'rejections.jsonl').read_text().splitlines()))
    last = [r['reveals'][-1]['step'] for r in selected.values()]
    print('Last reveal median, by step 20, median logical tail:',
          statistics.median(last),sum(x<=20 for x in last),
          statistics.median(len(r['trace'])-k for r,k in zip(selected.values(), last)))
    print(outcomes,returned,openings)
    for k in [6,8]:
        print(Counter(row[k] for row in rows),sum(row[k-1]==0 for row in rows))
    print('paired Rust us',sum(r['us'] for r in selected.values()))


if __name__ == '__main__':
    compare()
