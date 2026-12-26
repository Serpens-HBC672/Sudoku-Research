#!/usr/bin/env python3
"""Compute the published ranking from the preserved timing samples, in ms."""
import csv
import json
import statistics
import sys
from pathlib import Path

results = Path(__file__).resolve().parents[1] / 'results'
def read(path):
    return json.loads((results / path).read_text())

def stats(samples):
    if not samples:
        return (0, '', '', '')
    ms = [s * 1000 for s in samples]
    return (len(ms), *(f'{x:.3f}' for x in
                       (statistics.median(ms), min(ms), max(ms))))

rows = []
def add(name, version, fresh, warm=(), clock='in-process wall'):
    rows.append((name, version, *stats(fresh), *stats(warm), clock))

base = read('baseline/timings.json')
for language in sorted({r['language'] for r in base}):
    add(language, 'baseline', [r['seconds'] for r in base if r['language'] == language])
add('JavaScript', 'baseline', [read('baseline/js-baseline.json')['wallMs'] / 1000],
    clock='historical wall incl. trace I/O')

extra = read('additional/sequential-timings.json')
for language in sorted({r['language'] for r in extra}):
    clock = 'external wall incl. startup/output' if language in ('Lua', 'LuaJIT') else 'in-process wall'
    field = 'externalSeconds' if language in ('Lua', 'LuaJIT') else 'internalSeconds'
    add(language, 'baseline', [r[field] for r in extra if r['language'] == language], clock=clock)
add('PowerShell', 'baseline', [read('additional/powershell-full.json')['seconds']],
    clock='in-process wall incl. trace flushing')

js = read('javascript/optimized-timings.json')
warm_js = read('javascript/warm-timings.json')
variants = {r['variant'] for r in js}
winner = min(variants, key=lambda v: statistics.median(
    r['seconds'] for r in js if r['variant'] == v))
assert winner == 'optimized-transition', winner
add('JavaScript', 'optimized',
    [r['seconds'] for r in js if r['variant'] == winner],
    [r['seconds'] for r in warm_js if r['variant'] == winner and not r['warmup']])

native = read('native/native-timings.json')
for entrant in sorted({r['entrant'] for r in native}):
    add(entrant, 'optimized',
        [r['seconds'][0] for r in native if r['entrant'] == entrant and r['phase'] == 'fresh'],
        [t for r in native if r['entrant'] == entrant and r['phase'] == 'warm'
         for t in r['seconds'][r['warmupDiscarded']:]], clock='pinned in-process wall')

rows.sort(key=lambda r: float(r[3]))
writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
writer.writerow(('rank', 'implementation', 'version', 'fresh_n', 'fresh_median_ms',
                 'fresh_min_ms', 'fresh_max_ms', 'warm_n', 'warm_median_ms',
                 'warm_min_ms', 'warm_max_ms', 'clock'))
for i, row in enumerate(rows, 1):
    writer.writerow((i, *row))
# Bash is deliberately unranked: no completed original-board measurement.
writer.writerow(('', 'Bash', 'incomplete', 0, '', '', '', 0, '', '', '', '120 s cap'))
