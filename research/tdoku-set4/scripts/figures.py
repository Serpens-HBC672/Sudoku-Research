"""Deterministic, standalone GitHub figures from the paired records."""
import bisect
import csv
import math
from html import escape
from pathlib import Path

with open('data/paired.csv') as f:
    rows = list(csv.DictReader(f))
ink, gray, grid = '#142D45', '#445E70', '#CFDCE1'
rust, ss, amber = '#086853', '#334DAD', '#AA470F'
art = []


def label(x,y,s,size=17,color=ink,bold=False,anchor='start'):
    weight = 'bold' if bold else 'normal'
    art.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" font-weight="{weight}" text-anchor="{anchor}">{escape(s)}</text>')


def line(x,y,a,b,c=grid,w=1):
    art.append(f'<path stroke="{c}" stroke-width="{w}" d="M{x} {y}L{a} {b}"/>')


def begin(h,title,subtitle):
    art.clear()
    art.append(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 {h}" font-family="DejaVu Sans, sans-serif"><title>{escape(title)}</title>')
    art.append('<rect width="100%" height="100%" fill="#F8FAFA"/>')
    label(38,45,title,27,ink,True)
    label(38,78,subtitle,17,gray)


def finish(name):
    Path('figures/'+name+'.svg').write_text('\n'.join(art+['</svg>'])+'\n')


begin(545,'How many solutions arrive before the deadline?',
      '14,944 paired puzzles  /  Observed completions without a reveal  /  Logarithmic time axis')
r = sorted(int(t['rust_us'])/1e6 for t in rows if t['reveals']=='0')
s = sorted(int(t['ss_wall_ms'])/1000 for t in rows if t['ss_status']=='solved')
cross = s[len(r)]
x = lambda t: round(100+865*math.log(t/.01)/math.log(630/.01),1)
y = lambda n: round(424-300*n/7500,1)
for n in (0,1500,3000,4500,6000,7500):
    line(100,y(n),965,y(n))
    label(89,y(n)+5,f'{n:,}',15,gray,anchor='end')
for t in (.01,.1,1,10,60,300,630):
    line(x(t),124,x(t),424)
    label(x(t),450,str(t)+' s',15,gray,anchor='middle')
for times,color in [(r,rust),(s,ss)]:
    points=['100,424']
    for px in range(866):
        t = .01*63000**(px/865)
        h = y(bisect.bisect_right(times,t))
        if float(points[-1].split(',')[1])!=h:
            points.extend([f'{99+px},{points[-1].split(",")[1]}',f'{100+px},{h}'])
    points.append(f'965,{y(len(times))}')
    art.append(f'<polyline fill="none" stroke="{color}" stroke-width="4" points="{" ".join(points)}"/>')
label(440,357,f'Rust  ·  {len(r):,}',18,rust,True)
label(630,135,f'Studio  ·  {len(s):,}',18,ss,True)
line(x(cross),y(len(r)),x(cross)-60,248,ink,1.5)
art.append(f'<circle cx="{x(cross)}" cy="{y(len(r))}" r="6" fill="{ink}"/>')
label(x(cross)-70,240,f'Studio passes Rust at {cross:.1f} s',17,ink,True,'end')
label(38,495,'HoDoKu 2.3.0 and 2.6.0 both stay at zero. The time axis is per puzzle, not batch duration.',16,gray)
label(38,520,'Rust includes replay checks. Studio includes process startup. Both include trace work.',16,gray)
finish('deadlines')

begin(381,'Where the five Exocet labels appear',
      'Successful Studio paths only  /  Orange marks at least one accepted step carrying a flagged label')
for j,(name,test) in enumerate([('Both solved',lambda t:t['reveals']=='0'),
                                 ('Only Studio solved',lambda t:t['reveals']!='0'),
                                 ('All Studio solves',lambda t:True)]):
    group = [t for t in rows if t['ss_status']=='solved' and test(t)]
    count = sum(bool(t['ss_flags']) for t in group)
    p = count/len(group)
    cy = 135+j*72
    label(38,cy+6,name,18,ink,True)
    line(274,cy,756,cy,'#D9E3EC',30)
    line(274,cy,274+482*p,cy,amber,30)
    label(780,cy+6,f'{count:,} / {len(group):,}  ({p:.1%})',17,amber,True)
line(38,322,1000,322)
label(38,353,'The screen identifies paths for review. It cannot tell us which steps are invalid or indispensable.',16,gray)
finish('exposure')
