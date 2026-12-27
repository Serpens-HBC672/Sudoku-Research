"""Generate study plates directly from the archived rows."""
import csv
import gzip
import json
from collections import Counter
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle
from audit import DATA, ROOT

ink, teal, amber, red, blue, grey = '#142f46','#087969','#b6580c','#af3348','#275cab','#526579'
plt.rcParams.update({'font.family':'DejaVu Sans','text.color':ink,'font.size':12})

def plate(n,title,desc,height=5.1):
    fig = plt.figure(figsize=(11,height),facecolor='#f6f7fa')
    fig.text(.047,.916,'SUDOKU RESEARCH     /     HARDEST 1905                                  FIGURE  '+n,
             weight='bold',color=teal,size=10)
    fig.text(.045,.805,title,weight='bold',size=21)
    fig.text(.047,.731,desc,color=grey,size=12)
    return fig

def save(fig,name):
    fig.savefig(ROOT/'figures'/f'{name}.png',dpi=180)
    plt.close(fig)

paths = list(csv.DictReader((DATA/'paths.csv').open()))
cohort = list(csv.DictReader((DATA/'comparison.csv').open()))
fig = plate('01','Where the first stall occurred',
            'Of 16,037 paths that needed help, 15,128 had yet to place a digit.')
phases = Counter(r['phase'] for r in paths)
for i,(k,label,col) in enumerate([('zero','No deduction',red),('elimination','Eliminations only',amber),
                                  ('filled','At least one placement',blue)]):
    y = .555-.165*i
    fig.text(.047,y,label,va='center',weight='bold')
    n = phases[k]
    for width,color in [(.48,'#dfe5eb'),(.48*n/16037,col)]:
        fig.add_artist(Rectangle((.32,y-.032),width,.064,transform=fig.transFigure,fc=color))
    fig.text(.873,y,f'{n:,}',ha='right',va='center',weight='bold')
    fig.text(.963,y,f'{n/16037:.1%}',ha='right',va='center',color=grey)
fig.text(.047,.065,'Denominator   /   puzzles with at least one reveal. The other 32,598 finished by logic alone.',size=11,color=grey)
save(fig,'first-stall')

fig = plate('02','When did the engine need its last reveal?',
            'Each bar counts paths ending fallback use at that step. All 721 required three to five reveals.',5.8)
last = Counter(t['reveals'][-1]['step'] for t in map(json.loads,gzip.open(DATA/'rust5.jsonl.gz'))
               if t['fallbacks']>=3)
ax=fig.add_axes([.09,.19,.86,.46],facecolor='none')
ax.bar(list(last),list(last.values()),width=.82,color=[teal if x<=20 else amber for x in last])
ax.text(.58,.82,'673 of 721 by step 20',transform=ax.transAxes,weight='bold',size=15)
ax.text(.58,.69,'Median last reveal at step 10',transform=ax.transAxes,color=grey)
ax.set_xticks([3,5,10,15,20,25,30,36])
ax.set_xlabel('Step in the complete Rust path',labelpad=9)
ax.set_ylabel('Puzzles')
ax.spines[:].set_visible(False)
ax.tick_params(colors=grey,length=0,pad=6)
ax.set_axisbelow(True)
ax.grid(axis='y',color='#dfe5eb')
save(fig,'last-reveal')

fig = plate('03','What happened after a shared stop?',
            'Sudoku Studio Balanced on the 213 puzzles where Rust and both HoDoKu profiles found no first move.',6)
sub=[r for r in cohort if r['rust_prefix']==r['hd_steps']==r['expanded_steps']=='0']
def classify(t):
    if t['ss_outcome']=='AnalyzerGiveUp':
        return 'progress' if int(t['ss_steps']) else 'zero'
    return t['ss_outcome']

counts=Counter(map(classify,sub))
for i,(k,label,col) in enumerate([('Solved','Solved',teal),('progress','Progress, then gave up',blue),
                                  ('zero','No move, then gave up',ink),('WrongStep','Rejected a proposed step',red),
                                  ('UserCancelled','Cooperative cancellation',grey),('HardTimeout','Watchdog termination',grey)]):
    y=.607-i*.098
    fig.text(.047,y,label,va='center')
    fig.add_artist(Rectangle((.37,y-.023),.46*counts[k]/100,.046,transform=fig.transFigure,fc=col))
    fig.text(.855,y,str(counts[k]),weight='bold',va='center')
    fig.text(.957,y,f'{counts[k]/len(sub):.1%}',color=grey,ha='right',va='center')
save(fig,'opening')

# Pencil marks at the last accepted state, using the SS mask convention.
case = next(x for x in map(json.loads,(DATA/'rejections.jsonl').read_text().splitlines())
            if x['id']=='258')
state = case['wrong']
proposed = {(x['cell'],x['digit']) for x in state['step']['conclusions']}
false = {(x['cell'],x['digit']) for x in case['wrong_verified']}
fig = plt.figure(figsize=(11,6.6),facecolor='#f6f7fa')
ax = fig.add_axes([.047,.06,.52,.86])
ax.set_xlim(-.4,9.1)
ax.set_ylim(9.1,-.4)
ax.set_aspect('equal')
ax.axis('off')
for i,d in enumerate(state['grid']):
    y,x = divmod(i,9)
    ax.add_patch(Rectangle((x,y),1,1,fc='white'))
    if d!='0':
        ax.text(x+.5,y+.5,d,ha='center',va='center',size=17,weight='bold')
    else:
        for k in range(1,10):
            if not state['masks'][i] & (1<<(k-1)):
                continue
            cy,cx = divmod(k-1,3)
            px,py = x+(cx+.5)/3,y+(cy+.5)/3
            marked = (i,k) in proposed
            if marked:
                ax.add_patch(plt.Circle((px,py),.163,color=red if (i,k) in false else blue))
            ax.text(px,py,str(k),ha='center',va='center',size=9.6,
                    color='white' if marked else grey,weight='bold' if marked else 'normal')
for i in range(10):
    lw = 1.6 if i%3==0 else .42
    ax.plot([0,9],[i,i],color=ink,lw=lw)
    ax.plot([i,i],[0,9],color=ink,lw=lw)
    if i<9:
        ax.text(-.22,i+.5,i+1,ha='center',va='center',size=10,color=grey)
        ax.text(i+.5,-.22,i+1,ha='center',va='center',size=10,color=grey)
for y,txt,color,sz in [
        (.83,'FIGURE 04    /    STUDIO    /    #258',teal,11),
        (.725,'A rejected third step',ink,19),
        (.65,'JuniorExocetAdjacentTarget',grey,13),
        (.51,'Two solution digits at risk',red,14),
        (.45,'r4c2 = 4      r6c7 = 2',ink,14),
        (.32,'Three other proposed deletions',blue,13),
        (.26,'r4c2 ≠ 7    r6c7 ≠ 8    r6c8 ≠ 3',ink,13),
        (.13,'All five candidates remain on the board.',grey,11)]:
    fig.text(.598,y,txt,weight='bold' if color!=grey and y not in (.45,.26) else 'normal',
             color=color,size=sz)
save(fig,'rejected')
