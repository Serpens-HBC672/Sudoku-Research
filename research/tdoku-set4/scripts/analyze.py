"""Read only the checked-in tables. Run from research/tdoku-set4."""
import csv
import json
import math
import statistics
from collections import Counter
from datetime import datetime
from pathlib import Path

def table(name):
    with open('data/'+name+'.csv') as f:
        return list(csv.DictReader(f))

def info(name):
    return json.loads(Path('data/'+name+'.json').read_text())

def seconds(row):
    return int((datetime.fromisoformat(row['end'])-datetime.fromisoformat(row['start'])).total_seconds())

def quant(seq):
    v = sorted(seq)
    return statistics.median(v), v[(len(v)*95-1)//100]

jobs = table('jobs')
assert len({j['job'] for j in jobs})==len(jobs)
for run in info('runs'):
    batch = [j for j in jobs if int(j['run'])==run['run'] and int(j['attempt'])==run['attempt']]
    assert len(batch)==run['jobs']
    print('Run, attempt, elapsed s, runner s',run['run'],run['attempt'],seconds(run),sum(map(seconds,batch)))
print('Total runner hours',sum(map(seconds,jobs))/3600)
meta = info('rust')
census = table('census')
sizes = [int(row['n']) for row in census]
N = sum(sizes)
assert N==meta['size'] and sum(int(r['steps']) for r in census)==meta['steps']
assert sum(k*n for k,n in enumerate(sizes))==meta['total']
print('Census, zero, prefix, timer hours, solves/hour',N,sum(int(r['zero']) for r in census),
      sum(int(r['prefix']) for r in census),sum(int(r['us']) for r in census)/3.6e9,
      sizes[0]*3.6e9/sum(int(r['us']) for r in census))
rows = table('paired')
groups = json.loads(Path('../hdk4/samples.json').read_text())
idx = {int(r['id']):r for r in rows}
assert len(idx)==len(rows)==14944 and idx.keys()==set(sum(groups,[]))
for k,g in enumerate(groups):
    assert set(g)=={i for i,r in idx.items() if (r['zero_sample']=='1' if k==8 else
                       (r['main']=='1' and int(r['reveals'])==k))}

def both(r):
    return r['reveals']=='0' and r['ss_status']=='solved'

def shared(r):
    return r['ss_status']=='giveup' and r['ss_steps']==r['hd_steps']==r['rust_steps']=='0'

for label,g in [('all',rows),('pure Rust',[r for r in rows if r['reveals']=='0']),
                ('Rust stalled',[r for r in rows if r['reveals']!='0']),
                ('5+',[r for r in rows if int(r['reveals'])>=5]),
                ('supplement',[r for r in rows if r['zero_sample']=='1'])]:
    solved = [r for r in g if r['ss_status']=='solved']
    print(label,len(g),Counter(r['ss_status'] for r in g),'shared zero',sum(map(shared,g)),
          'SS solved with flag',sum(bool(r['ss_flags']) for r in solved),
          'first',sum(r['first_flag']=='1' for r in solved))
    if label in ('all','Rust stalled'):
        print(Counter(t for r in solved for t in r['ss_flags'].split()))
        print('SS first moves on successes',Counter(r['ss_first'] for r in solved).most_common(10))
print('HDK steps, zero, relation, warnings, affected',sum(int(r['hd_steps']) for r in rows),
      sum(r['hd_steps']=='0' for r in rows),Counter(r['hd_relation'] for r in rows),
      sum(int(r['hd_warnings']) for r in rows),sum(int(r['hd_warnings'])>0 for r in rows))
print('HDK first in supplement',Counter(r['hd_first'] for r in rows if r['zero_sample']=='1'))
print('SS steps, relation on shared stalls',sum(int(r['ss_steps']) for r in rows),
      Counter(r['ss_relation'] for r in rows if r['reveals']!='0' and r['ss_status']=='giveup'))
rejects = table('rejected')
assert {r['id'] for r in rows if r['ss_status']=='wrong_step'}=={r['id'] for r in rejects}
print('Rejected',Counter(r['technique'] for r in rejects),sum(len(r['conflicts'].split()) for r in rejects))
print('SS solved with flagged steps',sum(int(r['flag_steps']) for r in rows if r['ss_status']=='solved'))

# A hash-randomization approximation, with finite-population corrections.
estimate = variance = 0
for k,n in enumerate(sizes):
    sample = [idx[i] for i in groups[k]]
    m = len(sample)
    c = Counter(r['ss_status'] for r in sample)
    p = c['solved']/m
    print(k,n,m,c['solved'],c['giveup'],c['wrong_step'],m-c['solved']-c['giveup']-c['wrong_step'])
    estimate += n/N*p
    variance += (n/N)**2*(1-m/n)*p*(1-p)/(m-1)
print('SS projected coverage and 95% margin',estimate,1.96*math.sqrt(variance))

def performance():
    for title,g in [('paired',rows),('both',[r for r in rows if both(r)]),
                    ('both without flags',[r for r in rows if both(r) and not r['ss_flags']])]:
        print(title,len(g))
        for key in ['rust_us','hd230_us','hd260_us','ss_wall_ms','ss_internal_ms']:
            selection = [r for r in g if r[key]]
            ms = [int(r[key])/(1000 if key.endswith('_us') else 1) for r in selection]
            ratios = [int(r[key])*(1000 if key.endswith('_ms') else 1)/int(r['rust_us']) for r in selection]
            print(key,len(ms),'ms median,p95',quant(ms),'median ratio',round(statistics.median(ratios),3),
                  'Rust faster',sum(x>1 for x in ratios))
            if title!='paired' or key=='ss_internal_ms':
                continue
            # All attempts pay time. Only recorded no-reveal completions earn credit.
            hits = [t for r,t in zip(selection,ms)
                    if (r['reveals']=='0' if key=='rust_us' else key=='ss_wall_ms' and r['ss_status']=='solved')]
            print('hours, solves/hour',sum(ms)/3600000,len(hits)*3600000/sum(ms))
            print('completed by 1, 10, 30, 60, 120, 300, 630 s',
                  [sum(t<=1000*d for t in hits) for d in (1,10,30,60,120,300,630)])
performance()
times = sorted(int(r['ss_wall_ms']) for r in rows if r['ss_status']=='solved')
print('SS passes the final Rust count at ms',times[len(groups[0])])
for i in groups[7]:
    for mode in ('blind','ablated'):
        g = [r for r in table('legacy') if int(r['id'])==i and r['mode']==mode]
        print(i,mode,len(g),[int(r['step']) for r in g if r['technique']=='dynamicNishioChain'])
