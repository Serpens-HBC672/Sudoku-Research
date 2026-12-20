"""Convert WABT wasm-objdump -dx from the pinned unmodified binary to index tables."""
import argparse
import csv
import re
from collections import Counter
from pathlib import Path

H = re.compile(r"^([0-9a-f]+) func\[(\d+)\](?: <([^>]+)>)?:")
I = re.compile(r"^\s*([0-9a-f]+):[^|]*\|\s*(.*)$")
C = re.compile(r"^call (\d+)")
T = re.compile(r"^ - func\[(\d+)\] sig=(\d+)")
S = re.compile(r"^ - func\[(\d+)\] size=(\d+)")
E = re.compile(r"^  - elem\[(\d+)\] = ref.func:(\d+)")
D = re.compile(r"^ - segment\[(\d+)\] memory=(\d+) size=(\d+).*init i32=(\d+)")

def write(dest, head, rows):
    with dest.open('w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(head)
        w.writerows(rows)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('dump', type=Path)
    p.add_argument('output', type=Path)
    p.add_argument('--slice', nargs='*', type=int, default=[])
    a=p.parse_args()
    a.output.mkdir(parents=True, exist_ok=True)
    funcs={}; edges=[]; elements={}; segs={}; ty={}; sizes={}; curr=None; slices={}
    for raw in a.dump.open(encoding='utf-8',errors='replace'):
        line=raw.rstrip('\n')
        if (m:=H.match(line)):
            off,n,name=m.groups(); curr=int(n)
            funcs[curr]=[off,name or '',0,Counter(),[]]
            if curr in a.slice:slices[curr]=[line]
            continue
        if curr is None:
            if (m:=T.match(line)):ty[int(m[1])]=int(m[2])
            if (m:=S.match(line)):sizes[int(m[1])]=int(m[2])
            if (m:=E.match(line)):elements[int(m[1])]=int(m[2])
            if (m:=D.match(line)):segs[int(m[1])]=tuple(map(int,m.groups()[1:]))
            continue
        if not (m:=I.match(line)):continue
        offset, op=m.groups()
        if curr in slices:slices[curr].append(line)
        key=op.split(' ',1)[0]
        if key.startswith('local['):continue
        funcs[curr][2]+=1; funcs[curr][3][key]+=1
        if (m:=C.match(op)):
            target=int(m[1]);funcs[curr][4].append(target);edges.append((curr,'0x'+offset,target))
    assert len(funcs)==2133 and len(ty)==2161 and len(sizes)==2133 and len(elements)==779,(len(funcs),len(ty),len(sizes),len(elements))
    write(a.output/'functions.tsv',['func','file_offset','type','body_bytes','instruction_count','direct_calls','unique_targets','call_indirect','memory_ops','branches','export'],(
       (idx,'0x'+off,ty[idx],sizes[idx],ic,len(calls),len(set(calls)),count['call_indirect'],
        sum(n for k,n in count.items() if '.load' in k or '.store' in k),
        sum(count[x] for x in ('br','br_if','br_table','if')),name)
       for idx,(off,name,ic,count,calls) in funcs.items()))
    write(a.output/'direct-call-sites.tsv',['caller','file_offset','callee'],edges)
    write(a.output/'table-elements.tsv',['slot','function'],sorted(elements.items()))
    write(a.output/'data-segments.tsv',['segment','memory','size_bytes','linear_address'],((i,*ds) for i,ds in sorted(segs.items())))
    for i,lines in slices.items():
        (a.output/f'func-{i}.wasm-dis.txt').write_text('\n'.join(lines)+'\n')
    print(f"{len(funcs)} functions, {len(edges)} direct sites, {len(elements)} table slots, {len(segs)} data segments")
if __name__=='__main__':main()
