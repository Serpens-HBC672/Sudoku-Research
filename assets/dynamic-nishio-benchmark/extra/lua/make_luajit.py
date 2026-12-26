#!/usr/bin/env python3
"""Generate LuaJIT syntax equivalent to Lua 5.4 source. No solver changes."""
from pathlib import Path
src=Path(__file__).with_name('bench.lua')
s=src.read_text()
s=s.replace('-- Candidate masks use nine meaningful bits in native Lua integers.', '-- Nine effective mask bits in LuaJIT bit.* signed 32-bit operands.')
s=s.replace('local ALL, BUDGET', 'local band,bor,bnot,lshift,rshift=bit.band,bit.bor,bit.bnot,bit.lshift,bit.rshift\nlocal floor=math.floor\nlocal ALL, BUDGET',1)
pats={
'1<<(d-1)':'lshift(1,d-1)',
'(i-1)//9':'floor((i-1)/9)',
'(r-1)//3':'floor((r-1)/3)',
'(c-1)//3':'floor((c-1)/3)',
'1<<(c-1)':'lshift(1,c-1)',
'1<<(r-1)':'lshift(1,r-1)',
'1<<p':'lshift(1,p)',
'local function copy(t) return table.move(t,1,#t,1,{}) end':'local function copy(t) local a={} for i=1,#t do a[i]=t[i] end return a end',
'(m&1)':'band(m,1)',
'm=m>>1':'m=rshift(m,1)',
'm&BITS[d]':'band(m,BITS[d])',
'm[i]&(m[i]-1)':'band(m[i],m[i]-1)',
'm[i]&BITS[d]':'band(m[i],BITS[d])',
'mask|m[i]':'bor(mask,m[i])',
'm[i]&mask':'band(m[i],mask)',
'mask|BITS[d]':'bor(mask,BITS[d])',
'm[i]&~mask':'band(m[i],bnot(mask))',
'placed[u]|BITS[v]':'bor(placed[u],BITS[v])',
'used|BITS[rv]':'bor(used,BITS[rv])',
'used|BITS[cv]':'bor(used,BITS[cv])',
'used|BITS[g[j]]':'bor(used,BITS[g[j]])',
'ALL&~used&base[i]':'band(ALL,bnot(used),base[i])',
'ud[u][d]|UBITS[i][k]':'bor(ud[u][d],UBITS[i][k])',
'ud[u][d]&p':'band(ud[u][d],p)',
'ud[u][d]&~p':'band(ud[u][d],bnot(p))',
'm[i]&~BITS[d]':'band(m[i],bnot(BITS[d]))',
'placed[u]|BITS[d]':'bor(placed[u],BITS[d])',
'(k-1)//27':'floor((k-1)/27)',
'placed[u]&BITS[d]':'band(placed[u],BITS[d])',
'ALL&~used':'band(ALL,bnot(used))',
'table.unpack':'unpack',
'm[j]&~BITS[d]':'band(m[j],bnot(BITS[d]))',
}
for a,b in pats.items():
    assert a in s,a
    s=s.replace(a,b)
assert all(x not in s for x in ('&','|','<<','>>','//'))
src.with_name('bench_luajit.lua').write_text(s)
